use nusb::list_devices;
use std::error::Error;

// USB class codes (https://www.usb.org/defined-class-codes)
const CLASS_WIRELESS_CONTROLLER: u8 = 0xE0;
const SUBCLASS_RF_CONTROLLER: u8 = 0x01;
const PROTOCOL_BLUETOOTH_PRIMARY_CONTROLLER: u8 = 0x01;

/// Check whether a device exposes a Bluetooth primary (BR/EDR + LE) HCI controller interface.
fn is_bluetooth_hci(dev: &nusb::DeviceInfo) -> bool {
    dev.interfaces().any(|i| {
        i.class() == CLASS_WIRELESS_CONTROLLER
            && i.subclass() == SUBCLASS_RF_CONTROLLER
            && i.protocol() == PROTOCOL_BLUETOOTH_PRIMARY_CONTROLLER
    })
}

fn is_zephyr_bt_controller(dev: &nusb::DeviceInfo) -> bool {
    dev.product_string().map_or(false, |s| s.contains("Zephyr"))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    // Enumerate and keep only devices that match the Bluetooth HCI class codes
    let bt_devices: Vec<_> = list_devices().await?.filter(is_bluetooth_hci).collect();

    if bt_devices.is_empty() {
        println!("No Bluetooth HCI controller found");
        return Ok(());
    }

    for info in &bt_devices {
        println!(
            "Found Bluetooth HCI controller: {:04x}:{:04x}  product: {:<25}  serial: {:?}",
            info.vendor_id(),
            info.product_id(),
            info.product_string().unwrap_or("-"),
            info.serial_number()
        );
    }

    let zephyr_bt_controllers: Vec<_> = bt_devices.iter().filter(|d| is_zephyr_bt_controller(d)).collect();
    if zephyr_bt_controllers.is_empty() {
        println!("No Zephyr Bluetooth controller found");
        return Ok(());
    }

    let zephyr_bt_controller = zephyr_bt_controllers.first().unwrap();
    

    Ok(())
}