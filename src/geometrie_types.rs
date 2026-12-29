//! Types de données géométriques neutres, partagés par la simulation et le rendu.
//!
//! Extraits de `render.rs` au lot P3.1-E4-C. Ils ne contiennent aucun type GPU et ne
//! dépendent que de `bytemuck` ; leurs représentations mémoire sont inchangées.
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct EV {
    pub p: [f32; 3],
    pub n: [i8; 4],
    pub uv: [f32; 2],
    pub col: [u8; 4],
    pub tex: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct EInst {
    pub m: [[f32; 4]; 3],
    pub light: [f32; 4],
    pub tint: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct UV {
    pub p: [f32; 2],
    pub uv: [f32; 2],
    pub c: [f32; 4],
}

#[cfg(test)]
mod tests {
    use super::{EInst, EV, UV};
    use bytemuck::{bytes_of, cast_slice, from_bytes, Pod, Zeroable};

    fn exige_pod<T: Pod + Zeroable + Copy + Clone>() {}

    #[test]
    fn types_geometriques_pod_zeroable_et_valeurs_nulles() {
        exige_pod::<EV>();
        exige_pod::<EInst>();
        exige_pod::<UV>();

        let ev: EV = Zeroable::zeroed();
        assert_eq!(ev.p, [0.0; 3]);
        assert_eq!(ev.n, [0; 4]);
        assert_eq!(ev.uv, [0.0; 2]);
        assert_eq!(ev.col, [0; 4]);
        assert_eq!(ev.tex, 0);
        assert_eq!(EV::default().p, [0.0; 3]);

        let inst: EInst = Zeroable::zeroed();
        assert_eq!(inst.m, [[0.0; 4]; 3]);
        assert_eq!(inst.light, [0.0; 4]);
        assert_eq!(inst.tint, [0.0; 4]);

        let uv: UV = Zeroable::zeroed();
        assert_eq!(uv.p, [0.0; 2]);
        assert_eq!(uv.uv, [0.0; 2]);
        assert_eq!(uv.c, [0.0; 4]);

        assert!(bytes_of(&ev).iter().all(|&b| b == 0));
        assert!(bytes_of(&inst).iter().all(|&b| b == 0));
        assert!(bytes_of(&uv).iter().all(|&b| b == 0));
    }

    #[test]
    fn types_geometriques_taille_alignement_et_offsets() {
        use std::mem::{align_of, offset_of, size_of};

        assert_eq!(size_of::<EV>(), 32);
        assert_eq!(align_of::<EV>(), 4);
        assert_eq!(offset_of!(EV, p), 0);
        assert_eq!(offset_of!(EV, n), 12);
        assert_eq!(offset_of!(EV, uv), 16);
        assert_eq!(offset_of!(EV, col), 24);
        assert_eq!(offset_of!(EV, tex), 28);

        assert_eq!(size_of::<EInst>(), 80);
        assert_eq!(align_of::<EInst>(), 4);
        assert_eq!(offset_of!(EInst, m), 0);
        assert_eq!(offset_of!(EInst, light), 48);
        assert_eq!(offset_of!(EInst, tint), 64);

        assert_eq!(size_of::<UV>(), 32);
        assert_eq!(align_of::<UV>(), 4);
        assert_eq!(offset_of!(UV, p), 0);
        assert_eq!(offset_of!(UV, uv), 8);
        assert_eq!(offset_of!(UV, c), 16);
    }

    #[test]
    fn types_geometriques_valeurs_et_conversions_bytemuck() {
        let ev = EV {
            p: [1.5, -2.25, 3.0],
            n: [127, -128, 64, 0],
            uv: [0.25, 0.75],
            col: [10, 20, 30, 255],
            tex: 1001,
        };
        let octets = bytes_of(&ev);
        assert_eq!(octets.len(), 32);
        assert_eq!(octets.as_ptr(), (&ev as *const EV as *const u8));
        let relu: &EV = from_bytes(octets);
        assert_eq!(relu.p, ev.p);
        assert_eq!(relu.n, ev.n);
        assert_eq!(relu.uv, ev.uv);
        assert_eq!(relu.col, ev.col);
        assert_eq!(relu.tex, ev.tex);
        let evs = [ev, EV::default()];
        let brut: &[u8] = cast_slice(&evs);
        assert_eq!(brut.len(), 64);
        assert_eq!(brut.as_ptr(), evs.as_ptr() as *const u8);

        let inst = EInst {
            m: [
                [1.0, 0.0, 0.0, 0.5],
                [0.0, 1.0, 0.0, -0.5],
                [0.0, 0.0, 1.0, 2.0],
            ],
            light: [0.25, -1.0, 2.0, 3.0],
            tint: [1.0, 0.5, 0.25, -1.0],
        };
        let octets = bytes_of(&inst);
        assert_eq!(octets.len(), 80);
        assert_eq!(octets.as_ptr(), (&inst as *const EInst as *const u8));
        let relu: &EInst = from_bytes(octets);
        assert_eq!(relu.m, inst.m);
        assert_eq!(relu.light, inst.light);
        assert_eq!(relu.tint, inst.tint);
        let brut: &[u8] = cast_slice(std::slice::from_ref(&inst));
        assert_eq!(brut.len(), 80);

        let uv = UV {
            p: [12.5, 7.25],
            uv: [0.5, 0.75],
            c: [0.1, 0.2, 0.3, 0.4],
        };
        let octets = bytes_of(&uv);
        assert_eq!(octets.len(), 32);
        assert_eq!(octets.as_ptr(), (&uv as *const UV as *const u8));
        let relu: &UV = from_bytes(octets);
        assert_eq!(relu.p, uv.p);
        assert_eq!(relu.uv, uv.uv);
        assert_eq!(relu.c, uv.c);
        let brut: &[u8] = cast_slice(std::slice::from_ref(&uv));
        assert_eq!(brut.len(), 32);
    }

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
}
