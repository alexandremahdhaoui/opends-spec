// Copyright 2026 Alexandre Mahdhaoui
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub const OPENDS_UHID_DEVICE_NAME: &str = "OpenDsUHid";
pub const OPENDS_UHID_WIN32_PATH: &str = "\\\\.\\OpenDsUHid";
pub const OPENDS_UHID_NT_PATH: &str = "\\DosDevices\\Global\\OpenDsUHid";

pub const OPENDS_UHID_INTERFACE_VERSION: u32 = 1;

pub const OPENDS_MAX_REPORT_DESCRIPTOR: usize = 4096;
pub const OPENDS_MAX_REPORT: usize = 256;
pub const OPENDS_MAX_HARDWARE_IDS: usize = 1024;

const FILE_DEVICE_UNKNOWN: u32 = 0x0000_0022;
const FILE_WRITE_DATA: u32 = 0x0000_0002;
const METHOD_BUFFERED: u32 = 0;
const FUNCTION_BASE: u32 = 0x800;

pub const fn ctl_code(function: u32) -> u32 {
    (FILE_DEVICE_UNKNOWN << 16)
        | (FILE_WRITE_DATA << 14)
        | ((FUNCTION_BASE + function) << 2)
        | METHOD_BUFFERED
}

pub const IOCTL_OPENDS_SET_DEVICE_INFO: u32 = 0x0022_A000;
pub const IOCTL_OPENDS_SET_REPORT_DESCRIPTOR: u32 = 0x0022_A004;
pub const IOCTL_OPENDS_SET_HARDWARE_IDS: u32 = 0x0022_A008;
pub const IOCTL_OPENDS_CREATE_DEVICE: u32 = 0x0022_A00C;
pub const IOCTL_OPENDS_START_DEVICE: u32 = 0x0022_A010;
pub const IOCTL_OPENDS_SUBMIT_INPUT_REPORT: u32 = 0x0022_A014;
pub const IOCTL_OPENDS_GET_NEXT_EVENT: u32 = 0x0022_A018;
pub const IOCTL_OPENDS_GET_INTERFACE_VERSION: u32 = 0x0022_A01C;

pub const IOCTLS: &[(&str, u32)] = &[
    ("IOCTL_OPENDS_SET_DEVICE_INFO", IOCTL_OPENDS_SET_DEVICE_INFO),
    (
        "IOCTL_OPENDS_SET_REPORT_DESCRIPTOR",
        IOCTL_OPENDS_SET_REPORT_DESCRIPTOR,
    ),
    (
        "IOCTL_OPENDS_SET_HARDWARE_IDS",
        IOCTL_OPENDS_SET_HARDWARE_IDS,
    ),
    ("IOCTL_OPENDS_CREATE_DEVICE", IOCTL_OPENDS_CREATE_DEVICE),
    ("IOCTL_OPENDS_START_DEVICE", IOCTL_OPENDS_START_DEVICE),
    (
        "IOCTL_OPENDS_SUBMIT_INPUT_REPORT",
        IOCTL_OPENDS_SUBMIT_INPUT_REPORT,
    ),
    ("IOCTL_OPENDS_GET_NEXT_EVENT", IOCTL_OPENDS_GET_NEXT_EVENT),
    (
        "IOCTL_OPENDS_GET_INTERFACE_VERSION",
        IOCTL_OPENDS_GET_INTERFACE_VERSION,
    ),
];

pub const HID_USAGE_PAGE_GENERIC_DESKTOP: u8 = 0x01;
pub const HID_USAGE_GAMEPAD: u8 = 0x05;

#[repr(C, packed)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpendsDeviceInfo {
    pub interface_version: u32,
    pub vendor_id: u16,
    pub product_id: u16,
    pub version_number: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct OpendsOutputEvent {
    pub data_length: u32,
    pub data: [u8; OPENDS_MAX_REPORT],
}

impl OpendsDeviceInfo {
    pub const ENCODED_LEN: usize = 10;

    pub fn encode(&self) -> [u8; Self::ENCODED_LEN] {
        let mut bytes = [0u8; Self::ENCODED_LEN];

        bytes[0..4].copy_from_slice(&{ self.interface_version }.to_le_bytes());
        bytes[4..6].copy_from_slice(&{ self.vendor_id }.to_le_bytes());
        bytes[6..8].copy_from_slice(&{ self.product_id }.to_le_bytes());
        bytes[8..10].copy_from_slice(&{ self.version_number }.to_le_bytes());

        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ioctl_literal_is_exactly_what_the_ctl_code_formula_produces() {
        let expected = [
            IOCTL_OPENDS_SET_DEVICE_INFO,
            IOCTL_OPENDS_SET_REPORT_DESCRIPTOR,
            IOCTL_OPENDS_SET_HARDWARE_IDS,
            IOCTL_OPENDS_CREATE_DEVICE,
            IOCTL_OPENDS_START_DEVICE,
            IOCTL_OPENDS_SUBMIT_INPUT_REPORT,
            IOCTL_OPENDS_GET_NEXT_EVENT,
            IOCTL_OPENDS_GET_INTERFACE_VERSION,
        ];

        for (function, code) in expected.iter().enumerate() {
            assert_eq!(*code, ctl_code(function as u32), "function {function}");
        }
    }

    #[test]
    fn the_ioctl_table_lists_every_code_so_the_generator_cannot_miss_one() {
        assert_eq!(IOCTLS.len(), 8);

        for (index, (name, code)) in IOCTLS.iter().enumerate() {
            assert_eq!(*code, ctl_code(index as u32), "{name}");
        }
    }

    #[test]
    fn every_ioctl_code_is_distinct() {
        let codes = [
            IOCTL_OPENDS_SET_DEVICE_INFO,
            IOCTL_OPENDS_SET_REPORT_DESCRIPTOR,
            IOCTL_OPENDS_SET_HARDWARE_IDS,
            IOCTL_OPENDS_CREATE_DEVICE,
            IOCTL_OPENDS_START_DEVICE,
            IOCTL_OPENDS_SUBMIT_INPUT_REPORT,
            IOCTL_OPENDS_GET_NEXT_EVENT,
            IOCTL_OPENDS_GET_INTERFACE_VERSION,
        ];

        let mut sorted = codes.to_vec();
        sorted.sort_unstable();
        sorted.dedup();

        assert_eq!(sorted.len(), codes.len());
    }

    #[test]
    fn the_device_info_struct_is_packed_so_c_and_rust_agree_on_its_size() {
        assert_eq!(size_of::<OpendsDeviceInfo>(), OpendsDeviceInfo::ENCODED_LEN);
    }

    #[test]
    fn encoding_the_struct_matches_reading_its_bytes_directly() {
        let info = OpendsDeviceInfo {
            interface_version: OPENDS_UHID_INTERFACE_VERSION,
            vendor_id: 0x045E,
            product_id: 0x02FF,
            version_number: 0,
        };

        let encoded = info.encode();
        let raw = unsafe {
            std::slice::from_raw_parts(
                &info as *const OpendsDeviceInfo as *const u8,
                size_of::<OpendsDeviceInfo>(),
            )
        };

        assert_eq!(&encoded[..], raw);
    }

    #[test]
    fn the_output_event_is_large_enough_for_the_biggest_report() {
        assert_eq!(size_of::<OpendsOutputEvent>(), 4 + OPENDS_MAX_REPORT);
    }

    #[test]
    fn the_win32_path_and_the_nt_path_name_the_same_device() {
        assert!(OPENDS_UHID_WIN32_PATH.ends_with(OPENDS_UHID_DEVICE_NAME));
        assert!(OPENDS_UHID_NT_PATH.ends_with(OPENDS_UHID_DEVICE_NAME));
    }
}
