//! A format registered for the process is read by every registry made after,
//! `Stage::open`'s default one included. Its own test file, so the format it
//! registers for the process reaches no other test.

use openusd::{ar, sdf, tf};

struct Process;

impl sdf::FileFormat for Process {
    fn format_id(&self) -> tf::Token {
        "process".into()
    }

    fn extensions(&self) -> &[&str] {
        &["process"]
    }

    fn read_bytes(&self, _: ar::AssetBuffer, _: &str) -> Result<sdf::LayerData, sdf::FormatError> {
        Err(sdf::FormatError::Encode {
            reason: "unread".into(),
        })
    }

    fn write(
        &self,
        _: &dyn sdf::AbstractData,
        _: &mut dyn sdf::WriteSeek,
        _: &sdf::FileFormatArgs,
    ) -> Result<(), sdf::FormatError> {
        Err(sdf::FormatError::Encode {
            reason: "unwritten".into(),
        })
    }
}

static PROCESS: Process = Process;

/// How often a registry holds the process format.
fn held(registry: &sdf::LayerRegistry) -> usize {
    registry
        .formats()
        .iter()
        .filter(|f| std::ptr::addr_eq(**f, &PROCESS as &dyn sdf::FileFormat))
        .count()
}

/// Every registry made after holds it, once however often it is registered;
/// registries made before keep their formats.
#[test]
fn a_registered_format_is_read_by_later_registries() {
    let before = sdf::LayerRegistry::default();
    sdf::LayerRegistry::register_format(&PROCESS);
    sdf::LayerRegistry::register_format(&PROCESS);
    assert_eq!(held(&sdf::LayerRegistry::default()), 1);
    assert_eq!(held(&sdf::LayerRegistry::new(Box::new(ar::DefaultResolver::new()))), 1);
    assert_eq!(held(&before), 0);
    assert!(sdf::LayerRegistry::default().find_by_extension("process").is_some());
}
