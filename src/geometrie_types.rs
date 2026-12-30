//! Module de compatibilité (lot P3.1-F1) : les types géométriques neutres vivent dans `fanal-core`.
//!
//! L'ancien chemin `fanal::geometrie_types::{EV, EInst, UV}` reste valable et désigne
//! exactement les types de `fanal_core::geometrie_types` ; `fanal-render` expose
//! `fanal_render::render::{EV, EInst, UV}`.
pub use fanal_core::geometrie_types::{EInst, EV, UV};

#[cfg(test)]
mod tests {
    use super::{EInst, EV, UV};
    use bytemuck::Zeroable;

    #[test]
    fn types_geometriques_compatibles_avec_fanal_core() {
        let ev: EV = EV::default();
        let inst: EInst = Zeroable::zeroed();
        let uv: UV = Zeroable::zeroed();
        assert_eq!(ev.p, [0.0; 3]);
        assert_eq!(inst.light, [0.0; 4]);
        assert_eq!(uv.p, [0.0; 2]);
        let _: crate::geometrie_types::EV = ev;
        let _: crate::geometrie_types::EInst = inst;
        let _: crate::geometrie_types::UV = uv;
        let _: fanal_core::geometrie_types::EV = ev;
        let _: fanal_core::geometrie_types::EInst = inst;
        let _: fanal_core::geometrie_types::UV = uv;
        let c: fanal_core::geometrie_types::UV = uv;
        let _: crate::geometrie_types::UV = c;
        assert_eq!(c.p, [0.0; 2]);
    }
}
