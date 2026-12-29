//! Module de compatibilité (lot P3.1-F1) : les types géométriques neutres vivent dans `fanal-core`.
//!
//! Les anciens chemins `fanal::geometrie_types::{EV, EInst, UV}` et
//! `fanal::render::{EV, EInst, UV}` restent valables et désignent exactement les
//! types de `fanal_core::geometrie_types`.
pub use fanal_core::geometrie_types::{EInst, EV, UV};

#[cfg(test)]
mod tests {
    use super::{EInst, EV, UV};
    use bytemuck::Zeroable;

    #[test]
    fn anciens_chemins_render_et_identite_de_type() {
        let ev: crate::render::EV = EV::default();
        let inst: crate::render::EInst = Zeroable::zeroed();
        let uv: crate::render::UV = Zeroable::zeroed();
        assert_eq!(ev.p, [0.0; 3]);
        assert_eq!(inst.light, [0.0; 4]);
        assert_eq!(uv.p, [0.0; 2]);
        let _: crate::geometrie_types::EV = ev;
        let _: crate::geometrie_types::EInst = inst;
        let _: crate::geometrie_types::UV = uv;
        let _: crate::render::EV = ev;
        let _: crate::render::EInst = inst;
        let _: crate::render::UV = uv;
    }

    #[test]
    fn types_geometriques_compatibles_avec_fanal_core() {
        let ev: EV = EV::default();
        let inst: EInst = Zeroable::zeroed();
        let uv: UV = Zeroable::zeroed();
        let _: fanal_core::geometrie_types::EV = ev;
        let _: fanal_core::geometrie_types::EInst = inst;
        let _: fanal_core::geometrie_types::UV = uv;
        let c: fanal_core::geometrie_types::UV = uv;
        let _: crate::geometrie_types::UV = c;
        assert_eq!(c.p, [0.0; 2]);
    }
}
