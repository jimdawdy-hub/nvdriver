// The selectors below are copied verbatim from the two sides of upstream PR 350.
use nv_rs_core::gpu::chip_arch::BootId;

mod before { // 9c5d74c469c867c877268751a3ff8531e75e5bd7
    use super::BootId;
    pub struct Device(pub BootId);
    impl Device {
        fn boot_id(&self) -> BootId { self.0 }
        pub fn golden_classes(&self) -> (u32, u32) {
        use nv_rs_core::gpu::chip_arch::ArchFamily;
        let Some(profile) = self.boot_id().profile() else {
            return (0xc56f, 0xc797);
        };
        match profile.family {
            ArchFamily::Turing => (0xc46f, 0xc597),
            ArchFamily::Ampere if profile.boot42_impl == 0x0 => (0xc56f, 0xc697),
            ArchFamily::Ampere => (0xc56f, 0xc797),
            ArchFamily::Ada => (0xc56f, 0xc997),
            ArchFamily::Hopper => (0xc86f, 0xcb97),
            ArchFamily::Blackwell1 | ArchFamily::Blackwell2 | ArchFamily::Rubin => (0xc96f, 0xcd97),
            _ => (0xc56f, 0xc797),
        }
    }
    }
    pub(crate) const fn channel_class_for_family(
    family: nv_rs_core::gpu::chip_arch::ArchFamily,
) -> u32 {
    use nv_rs_core::gpu::chip_arch::ArchFamily;
    match family {
        ArchFamily::Turing => 0xc46f,
        ArchFamily::Ampere | ArchFamily::Ada => 0xc56f,
        ArchFamily::Hopper => 0xc86f,
        ArchFamily::Blackwell1 | ArchFamily::Blackwell2 | ArchFamily::Rubin => 0xc96f,
        _ => 0xc56f,
    }
}
}

mod after { // 1d0e760c57ed8dd30f100ad0701896e7ee8c5e81
    use super::BootId;
    pub struct Device(pub BootId);
    impl Device {
        fn boot_id(&self) -> BootId { self.0 }
        pub fn golden_classes(&self) -> (u32, u32) {
        use nv_rs_core::gpu::chip_arch::ArchFamily;
        let Some(profile) = self.boot_id().profile() else {
            return (0xc56f, 0xc797);
        };
        match profile.family {
            ArchFamily::Turing => (0xc46f, 0xc597),
            ArchFamily::Ampere if profile.boot42_impl == 0x0 => (0xc56f, 0xc697),
            ArchFamily::Ampere => (0xc56f, 0xc797),
            ArchFamily::Ada => (0xc56f, 0xc997),
            ArchFamily::Hopper => (0xc86f, 0xcb97),
            ArchFamily::Blackwell1 => (0xc96f, 0xcd97),
            ArchFamily::Blackwell2 | ArchFamily::Rubin => (0xca6f, 0xce97),
            _ => (0xc56f, 0xc797),
        }
    }
    }
    pub(crate) const fn channel_class_for_family(
    family: nv_rs_core::gpu::chip_arch::ArchFamily,
) -> u32 {
    use nv_rs_core::gpu::chip_arch::ArchFamily;
    match family {
        ArchFamily::Turing => 0xc46f,
        ArchFamily::Ampere | ArchFamily::Ada => 0xc56f,
        ArchFamily::Hopper => 0xc86f,
        ArchFamily::Blackwell1 => 0xc96f,
        ArchFamily::Blackwell2 | ArchFamily::Rubin => 0xca6f,
        _ => 0xc56f,
    }
}
}

#[test]
fn gb206_class_selection_against_the_build8_hardware_record() {
    let id = BootId::from_pmc_boot(0x1b6000a1, 0x1b6a1000);
    let family = id.profile().unwrap().family;
    let old = before::Device(id).golden_classes();
    let new = after::Device(id).golden_classes();
    assert_eq!(old.0, before::channel_class_for_family(family));
    assert_eq!(new.0, after::channel_class_for_family(family));
    assert_eq!(old, (0xc96f, 0xcd97));
    assert_eq!(new, (0xca6f, 0xce97));
}
