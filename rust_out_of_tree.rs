// SPDX-License-Identifier: GPL-2.0

//! Rust out-of-tree sample

use kernel:: {
    ioctl::_IO,
    prelude::*,
};

use core::ffi::c_int;

extern "C" {
    fn soma(a: c_int, b: c_int) -> c_int;
}

const RUST_MISC_DEV_HELLO: u32 = _IO('|' as u32, 0x80);

module! {
    type: RustOutOfTree,
    name: "rust_out_of_tree",
    author: "Rust for Linux Contributors",
    description: "Rust out-of-tree sample",
    license: "GPL",
}

#[pin_data(PinnedDrop)]
struct RustOutOfTree {
    #[pin]
    _miscdev: kernel::miscdevice::MiscDeviceRegistration<RustOutOfTreeDevice>,
}

impl kernel::InPlaceModule for RustOutOfTree {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        pr_info!("Rust out-of-tree sample (init)\n");

        let resultado = unsafe { soma(10, 20) };
        pr_info!("Resultado da soma C: {}\n", resultado);

        let options = kernel::miscdevice::MiscDeviceOptions {
            name: kernel::c_str!("rust-misc-device"),
        };

        try_pin_init!(Self {
            _miscdev <- kernel::miscdevice::MiscDeviceRegistration::register(options),
        })
    }
}

#[pinned_drop]
impl PinnedDrop for RustOutOfTree {
    fn drop(self: Pin<&mut Self>) {
        pr_info!("Rust out-of-tree sample (exit)\n");
    }
}

#[pin_data]
struct RustOutOfTreeDevice {
    dev: kernel::types::ARef<kernel::device::Device>,
}

#[vtable]
impl kernel::miscdevice::MiscDevice for RustOutOfTreeDevice {
    type Ptr = Pin<KBox<Self>>;

    fn open(
        file: &kernel::fs::File,
        misc: &kernel::miscdevice::MiscDeviceRegistration<Self>,
    ) -> Result<Pin<KBox<Self>>> {
        let dev = kernel::types::ARef::from(misc.device());

        dev_info!(
            dev,
            "Opening Rust Misc Device Sample (uid = {})\n",
            file.cred().euid().into_uid_in_current_ns()
        );

        KBox::try_pin_init(
            try_pin_init! {
                RustOutOfTreeDevice {
                    dev: dev,
                }
            },
            GFP_KERNEL,
        )
    }

    fn ioctl(
        me: Pin<&RustOutOfTreeDevice>,
        _file: &kernel::fs::File,
        cmd: u32,
        arg: usize,
    ) -> Result<isize> {
        dev_info!(me.dev, "IOCTLing Rust Out Of Tree Device\n");

        let size = kernel::ioctl::_IOC_SIZE(cmd);

        match cmd {
            RUST_MISC_DEV_HELLO => {
                dev_info!(me.dev, "-> hello received (size {}, arg {})\n", size, arg);
                Ok(100)
            }
            _ => {
                dev_err!(me.dev, "-> IOCTL not recognised: {}\n", cmd);
                Err(ENOTTY)
            }
        }
    }
}
