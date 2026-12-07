//! Copiado do NoOBS (`rust/src/ffi/mod.rs`). O NoOBS é da edição 2021 do Rust, em que uma
//! `unsafe fn` já vale como bloco `unsafe`: o `allow` abaixo mantém a cópia igual ao original.
//!
//! Camada 1: bindings raw das DLLs. As DLLs são carregadas sob demanda via
//! `libloading`, então o
//! exe sobe (e o `startup_check` consegue mostrar a mensagem de "falta
//! arquivo") mesmo sem elas ao lado.

#![allow(unsafe_op_in_unsafe_fn)]

pub mod ffmpeg;

/// Declara uma tabela de funções de uma DLL e o `load` que resolve todas.
/// Falta de QUALQUER símbolo faz o carregamento inteiro falhar — melhor
/// descobrir no arranque do que no meio de uma gravação.
#[macro_export]
macro_rules! dll_api {
    (
        $(#[$meta:meta])*
        pub struct $Api:ident;
        $( $(#[$fmeta:meta])* fn $name:ident($($arg:ident : $ty:ty),* $(,)?) $(-> $ret:ty)?; )*
    ) => {
        $(#[$meta])*
        pub struct $Api {
            _lib: ::libloading::Library,
            $( $(#[$fmeta])* pub $name: unsafe extern "C" fn($($ty),*) $(-> $ret)?, )*
        }

        impl $Api {
            /// Resolve todos os símbolos de `lib`.
            ///
            /// # Safety
            /// As assinaturas declaradas têm que casar com a DLL.
            pub unsafe fn load(lib: ::libloading::Library) -> Result<Self, ::libloading::Error> {
                Ok(Self {
                    $(
                        $name: *lib.get::<unsafe extern "C" fn($($ty),*) $(-> $ret)?>(
                            concat!(stringify!($name), "\0").as_bytes(),
                        )?,
                    )*
                    _lib: lib,
                })
            }
        }
    };
}

/// `*const c_char` → `String` (UTF-8, como o FFmpeg;).
///
/// # Safety
/// `p` nulo ou apontando para string C terminada em zero.
pub unsafe fn cstr_to_string(p: *const std::os::raw::c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}
