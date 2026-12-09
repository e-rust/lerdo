//! O worker Python (`trainer/lerdo_trainer`) vai dentro do executável e é gravado na pasta
//! do app ao abrir: o app publicado é um arquivo só, e o worker sempre bate com a versão do app.

use std::path::PathBuf;

/// O pacote, como o Python o importa (`python -m lerdo_trainer`).
pub const PACKAGE: &str = "lerdo_trainer";

const FILES: &[(&str, &str)] = &[
    ("__init__.py", include_str!("../../trainer/lerdo_trainer/__init__.py")),
    ("anomaly.py", include_str!("../../trainer/lerdo_trainer/anomaly.py")),
    ("__main__.py", include_str!("../../trainer/lerdo_trainer/__main__.py")),
    ("augment.py", include_str!("../../trainer/lerdo_trainer/augment.py")),
    ("classify.py", include_str!("../../trainer/lerdo_trainer/classify.py")),
    ("detdata.py", include_str!("../../trainer/lerdo_trainer/detdata.py")),
    ("detect.py", include_str!("../../trainer/lerdo_trainer/detect.py")),
    ("envinfo.py", include_str!("../../trainer/lerdo_trainer/envinfo.py")),
    ("events.py", include_str!("../../trainer/lerdo_trainer/events.py")),
    ("gpuaug.py", include_str!("../../trainer/lerdo_trainer/gpuaug.py")),
    ("groups.py", include_str!("../../trainer/lerdo_trainer/groups.py")),
    ("hubdata.py", include_str!("../../trainer/lerdo_trainer/hubdata.py")),
    ("extdata.py", include_str!("../../trainer/lerdo_trainer/extdata.py")),
    ("imgcache.py", include_str!("../../trainer/lerdo_trainer/imgcache.py")),
    ("letterbox.py", include_str!("../../trainer/lerdo_trainer/letterbox.py")),
    ("perf.py", include_str!("../../trainer/lerdo_trainer/perf.py")),
    ("onnx_utils.py", include_str!("../../trainer/lerdo_trainer/onnx_utils.py")),
    ("predict.py", include_str!("../../trainer/lerdo_trainer/predict.py")),
    ("predict_shapes.py", include_str!("../../trainer/lerdo_trainer/predict_shapes.py")),
    ("segment.py", include_str!("../../trainer/lerdo_trainer/segment.py")),
    ("similarity.py", include_str!("../../trainer/lerdo_trainer/similarity.py")),
    ("suggest.py", include_str!("../../trainer/lerdo_trainer/suggest.py")),
    ("tabdata.py", include_str!("../../trainer/lerdo_trainer/tabdata.py")),
    ("tabonnx.py", include_str!("../../trainer/lerdo_trainer/tabonnx.py")),
    ("tabular.py", include_str!("../../trainer/lerdo_trainer/tabular.py")),
    ("forecast.py", include_str!("../../trainer/lerdo_trainer/forecast.py")),
    ("patterns.py", include_str!("../../trainer/lerdo_trainer/patterns.py")),
    ("tabhub.py", include_str!("../../trainer/lerdo_trainer/tabhub.py")),
    ("watch.py", include_str!("../../trainer/lerdo_trainer/watch.py")),
    ("pose.py", include_str!("../../trainer/lerdo_trainer/pose.py")),
    ("motion.py", include_str!("../../trainer/lerdo_trainer/motion.py")),
    ("weights.py", include_str!("../../trainer/lerdo_trainer/weights.py")),
];

/// O nome antigo do app (PaddLearn): o pacote e o `.pth` dele saem na primeira abertura.
const OLD_PACKAGE: &str = "paddlearn_trainer";
const OLD_PTH: &str = "paddlearn.pth";

/// A pasta que contém o pacote (vai no `sys.path` do Python pelo `lerdo.pth`), na pasta do
/// ambiente.
pub fn root() -> PathBuf {
    crate::pyenv::env_dir().join("trainer")
}

/// Grava o pacote (só o que mudou) e, com o Python já instalado, o `.pth` que o põe no caminho.
/// O `.pth` é o jeito de achar o pacote com `python -I`, que ignora `PYTHONPATH`.
pub fn install() -> Result<(), String> {
    let dir = root().join(PACKAGE);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
    for (name, text) in FILES {
        let path = dir.join(name);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(*text) {
            std::fs::write(&path, text).map_err(|e| format!("Não foi possível gravar {}: {e}", path.display()))?;
        }
    }
    let _ = std::fs::remove_dir_all(root().join(OLD_PACKAGE));
    let site = crate::pyenv::python_dir().join("Lib").join("site-packages");
    if site.is_dir() {
        let _ = std::fs::remove_file(site.join(OLD_PTH));
        let pth = site.join("lerdo.pth");
        let line = format!("{}\n", root().display());
        if std::fs::read_to_string(&pth).ok() != Some(line.clone()) {
            std::fs::write(&pth, line).map_err(|e| format!("Não foi possível gravar {}: {e}", pth.display()))?;
        }
    }
    Ok(())
}
