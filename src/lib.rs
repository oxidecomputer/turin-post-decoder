// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Copyright 2026 Oxide Computer Company

/// Decoded POST code from an AMD Turin processor.
pub enum PostCode {
    /// PMU (Platform Management Unit) training progress code.
    Pmu(PmuCode),
    /// ASP bootloader status code.
    Bootloader(BootloaderInfo),
    /// ABL (AGESA Bootloader) test point with a known meaning.
    Abl(AblCode),
    /// Code in the ABL range (0xEA00xxxx) but not in the lookup table.
    UnknownAbl(u32),
    /// One of the values that follow TpAcgDbErrorStart. Only [`Decoder`]
    /// produces these, as they can only be told apart by position.
    AcgDbError(AcgDbErrorCode),
    /// Oxide-specific code (0x1DExxxxx)
    Oxide(OxideCode),
    /// Host OS boot stage (0x1DE0Bxxx).
    HostBootStage(HostBootStageCode),
    /// Code in the Oxide range (0x1DExxxxx) but not in the lookup table.
    UnknownOxide(u32),
    /// Completely unrecognised POST code.
    Unknown(u32),
}

/// PMU training progress extracted from a 0xEA01xxxx code.
pub struct PmuCode {
    /// The raw 32-bit POST code.
    pub code: u32,
    /// UMC channel number (0–0xB).
    pub umc_channel: u16,
    /// Physical board DIMM slot letter (A–L), or "unknown".
    pub board_dimm: &'static str,
    /// Training phase (0 or 1).
    pub training_phase: u16,
    /// PMU progress code (low byte).
    pub progress_code: u16,
}

/// ASP bootloader status information.
pub struct BootloaderInfo {
    /// The raw 32-bit POST code.
    pub code: u32,
    /// Which ASP component: "ASP FMC", "ASP BL2", or "ASP TEE".
    pub source: &'static str,
    /// Symbolic name of the status (e.g. "BL_OK").
    pub name: &'static str,
    /// Numeric status byte.
    pub status: u8,
    /// Human-readable description.
    pub description: &'static str,
}

/// A known ABL test point.
pub struct AblCode {
    /// The raw 32-bit POST code.
    pub code: u32,
    /// Symbolic name (e.g. "TpProcMemDramInit").
    pub name: &'static str,
    /// Human-readable description.
    pub description: &'static str,
}

/// One value from an "ApcbConfgGet DbError" group, which reports an APCB
/// token that ABL looked up and did not find.
pub struct AcgDbErrorCode {
    /// The raw 32-bit POST code.
    pub code: u32,
    /// What this value is, from its position in the group.
    pub part: AcgDbErrorPart,
}

/// The values in an "ApcbConfgGet DbError" group, in the order they appear.
pub enum AcgDbErrorPart {
    /// Upper 16 bits of the APCB token ID.
    TokenHigh(u16),
    /// Lower 16 bits, which complete the token ID.
    Token {
        /// The full 32-bit APCB token ID.
        uid: u32,
        /// The token's name, if it is in the lookup table.
        name: Option<&'static str>,
    },
    /// The APCB token type (APCB_TYPE_TOKEN_*).
    TokenType(u16),
    /// The fourth value. Its meaning is not documented; 0x0225 has been
    /// seen for every token not found.
    Status(u16),
    /// Any further value before TpAcgDbErrorEnd.
    Extra(u16),
}

/// An Oxide-specific code
pub struct OxideCode {
    /// The raw 32-bit POST code.
    pub code: u32,
    /// Symbolic name
    pub name: &'static str,
    /// Human-readable description.
    pub description: &'static str,
}

/// A host OS boot stage code (0x1DE0_BXXX).
pub struct HostBootStageCode {
    /// The raw 32-bit POST code.
    pub code: u32,
    /// Boot stage number (the low 12 bits).
    pub stage: u16,
}

impl PostCode {
    /// Format the decoded POST code as lines suitable for printing.
    pub fn lines(&self) -> Vec<String> {
        match self {
            PostCode::Pmu(pmu) => {
                let phase = match pmu.training_phase {
                    0 => "phase 0",
                    1 => "phase 1",
                    _ => "unknown",
                };
                vec![
                    format!("PMU Code: 0x{:08x}", pmu.code),
                    format!(
                        "  UMC channel:    0x{:x} ({})",
                        pmu.umc_channel, pmu.umc_channel
                    ),
                    format!("  Board DIMM:     {}", pmu.board_dimm),
                    format!(
                        "  Training phase: {} ({phase})",
                        pmu.training_phase
                    ),
                    format!(
                        "  Progress code:  0x{:02x} ({})",
                        pmu.progress_code, pmu.progress_code
                    ),
                ]
            }
            PostCode::Bootloader(info) => vec![
                format!("Bootloader Code: 0x{:08x}", info.code),
                format!("  Source:  {}", info.source),
                format!("  Status:  {} (0x{:02x})", info.name, info.status),
                format!("  Detail:  {}", info.description),
            ],
            PostCode::Abl(abl) => vec![
                format!("ABL Code: 0x{:08x}", abl.code),
                format!("  Name:   {}", abl.name),
                format!("  Detail: {}", abl.description),
            ],
            PostCode::UnknownAbl(code) => vec![
                format!("ABL Code: 0x{code:08x}"),
                "  Unknown ABL test point (no matching entry)".to_string(),
            ],
            PostCode::AcgDbError(info) => {
                let detail = match &info.part {
                    AcgDbErrorPart::TokenHigh(v) => {
                        format!("token ID upper half 0x{v:04x}")
                    }
                    AcgDbErrorPart::Token { uid, name } => format!(
                        "token 0x{uid:08x} ({})",
                        name.unwrap_or("unknown token")
                    ),
                    AcgDbErrorPart::TokenType(v) => {
                        let ty = match v {
                            0 => "boolean",
                            1 => "1 byte",
                            2 => "2 bytes",
                            4 => "4 bytes",
                            _ => "unknown",
                        };
                        format!("token type {v} ({ty})")
                    }
                    AcgDbErrorPart::Status(v) => format!("status 0x{v:04x}"),
                    AcgDbErrorPart::Extra(v) => {
                        format!("extra value 0x{v:04x}")
                    }
                };
                vec![
                    format!("ABL Code: 0x{:08x}", info.code),
                    format!("  ApcbConfgGet DbError: {detail}"),
                ]
            }
            PostCode::Oxide(info) => vec![
                format!("Oxide Code: 0x{:08x}", info.code),
                format!("  Name:   {}", info.name),
                format!("  Detail: {}", info.description),
            ],
            PostCode::HostBootStage(info) => vec![
                format!("Oxide Code: 0x{:08x}", info.code),
                format!(
                    "  Host OS boot stage {} (0x{:03x})",
                    info.stage, info.stage
                ),
            ],
            PostCode::UnknownOxide(code) => vec![
                format!("Oxide Code: 0x{code:08x}"),
                "  Unknown Oxide code (no matching entry)".to_string(),
            ],
            PostCode::Unknown(code) => {
                vec![format!("Unknown POST code: 0x{code:08x}")]
            }
        }
    }
}

/// Decode a 32-bit AMD Turin POST code.
pub fn decode(code: u32) -> PostCode {
    // PMU codes: 0xEA01xyzz
    if code & 0xffff0000 == 0xea010000 {
        let lower = (code & 0xffff) as u16;
        let x = (lower >> 12) & 0xf;
        let y = (lower >> 8) & 0xf;
        let zz = lower & 0xff;
        return PostCode::Pmu(PmuCode {
            code,
            umc_channel: x,
            board_dimm: umc_to_board_dimm(x),
            training_phase: y,
            progress_code: zz,
        });
    }

    // Bootloader codes
    if let Some(info) = decode_bootloader(code) {
        return PostCode::Bootloader(info);
    }

    // ABL test point lookup
    if let Some((name, description)) = look_up_abl(code) {
        return PostCode::Abl(AblCode { code, name, description });
    }

    // Unknown but in the ABL range
    if code & 0xff000000 == 0xea000000 {
        return PostCode::UnknownAbl(code);
    }

    // Oxide codes
    if let Some((name, description)) = look_up_oxide(code) {
        return PostCode::Oxide(OxideCode { code, name, description });
    }

    // Host OS boot stage codes: 0x1DE0_BXXX where XXX is the stage
    if code & 0xfffff000 == 0x1de0b000 {
        return PostCode::HostBootStage(HostBootStageCode {
            code,
            stage: (code & 0xfff) as u16,
        });
    }

    // Unknown but in the Oxide range
    if code & 0xfff00000 == 0x1de00000 {
        return PostCode::UnknownOxide(code);
    }

    PostCode::Unknown(code)
}

const ACG_DB_ERROR_START: u32 = 0xEA00_0ACE;
const ACG_DB_ERROR_END: u32 = 0xEA00_0ACF;

/// Decodes a sequence of POST codes in the order they were emitted.
///
/// Unlike [`decode`], this recognises the values between TpAcgDbErrorStart
/// and TpAcgDbErrorEnd as an APCB token ID, type and status, which would
/// otherwise decode as unknown or unrelated ABL test points.
#[derive(Default)]
pub struct Decoder {
    acg: Option<AcgState>,
}

struct AcgState {
    index: u8,
    high: u16,
}

impl Decoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Decode the next POST code in the sequence.
    pub fn decode(&mut self, code: u32) -> PostCode {
        if code == ACG_DB_ERROR_START {
            self.acg = Some(AcgState { index: 0, high: 0 });
            return decode(code);
        }

        let Some(state) = &mut self.acg else {
            return decode(code);
        };

        if code == ACG_DB_ERROR_END || code & 0xffff0000 != 0xea000000 {
            self.acg = None;
            return decode(code);
        }

        let value = (code & 0xffff) as u16;
        let part = match state.index {
            0 => {
                state.high = value;
                AcgDbErrorPart::TokenHigh(value)
            }
            1 => {
                let uid = u32::from(state.high) << 16 | u32::from(value);
                AcgDbErrorPart::Token { uid, name: look_up_apcb_token(uid) }
            }
            2 => AcgDbErrorPart::TokenType(value),
            3 => AcgDbErrorPart::Status(value),
            _ => AcgDbErrorPart::Extra(value),
        };
        state.index = state.index.saturating_add(1);

        PostCode::AcgDbError(AcgDbErrorCode { code, part })
    }
}

fn umc_to_board_dimm(umc: u16) -> &'static str {
    match umc {
        0 => "C",
        1 => "E",
        2 => "F",
        3 => "A",
        4 => "B",
        5 => "D",
        6 => "I",
        7 => "K",
        8 => "L",
        9 => "G",
        10 => "H",
        11 => "J",
        _ => "unknown",
    }
}

fn decode_bootloader(code: u32) -> Option<BootloaderInfo> {
    let source = match code & 0xff000000 {
        0xaa000000 => "ASP FMC",
        0xee000000 => {
            if code & 0xfff00000 == 0xee100000 {
                "ASP BL2"
            } else {
                "ASP TEE"
            }
        }
        0xed000000 => "ASP TEE",
        _ => return None,
    };

    let status = (code & 0xff) as u8;
    let (name, description) = look_up_bootloader_status(status);

    Some(BootloaderInfo { code, source, name, status, description })
}

fn look_up_bootloader_status(status: u8) -> (&'static str, &'static str) {
    match status {
        // Error codes 0x00-0x9F
        0x00 => ("BL_OK", "Success"),
        0x01 => ("BL_ERR_GENERIC", "Generic Error Code"),
        0x02 => ("BL_ERR_MEMORY", "Generic Memory Error"),
        0x03 => ("BL_ERR_BUFFER_OVERFLOW", "Buffer Overflow"),
        0x04 => ("BL_ERR_INVALID_PARAMETER", "Invalid Parameter(s)"),
        0x05 => ("BL_ERR_DATA_LENGTH", "Invalid Data Length"),
        0x06 => ("BL_ERR_DATA_ALIGNMENT", "Data Alignment Error"),
        0x07 => ("BL_ERR_NULL_PTR", "Null Pointer Error"),
        0x08 => ("BL_ERR_FUNCTION_NOT_SUPPORTED", "Unsupported Function"),
        0x09 => ("BL_ERR_INVALID_SERVICE_ID", "Invalid Service ID"),
        0x0A => ("BL_ERR_INVALID_ADDRESS", "Invalid Address"),
        0x0B => ("BL_ERR_OUT_OF_RESOURCES", "Out of Resource Error"),
        0x0C => ("BL_ERR_TIMEOUT", "Timeout"),
        0x0D => ("BL_ERR_DATA_ABORT", "Data abort exception"),
        0x0E => ("BL_ERR_PREFETCH_ABORT", "Prefetch abort exception"),
        0x0F => ("BL_ERR_BOUNDARY_CHECK", "Out of Boundary Condition Reached"),
        0x10 => ("BL_ERR_DATA_CORRUPTION", "Data corruption"),
        0x11 => ("BL_ERR_INVALID_COMMAND", "Invalid command"),
        0x12 => {
            ("BL_ERR_INCORRECT_PACKAGE_TYPE", "Incorrect package type from BR")
        }
        0x13 => (
            "BL_ERR_GET_FW_HEADER",
            "Failed to retrieve FW header during validation",
        ),
        0x14 => ("BL_ERR_KEY_SIZE", "Key size not supported"),
        0x15 => ("BL_ERR_AGESA0", "Agesa0 verification error"),
        0x16 => ("BL_ERR_SMUFW", "SMU FW verification error"),
        0x17 => ("BL_ERR_OEMSIGNING", "OEM SIGNING KEY verification error"),
        0x18 => ("BL_ERR_FWVALIDATION", "Generic FW Validation error"),
        0x19 => ("BL_ERR_CCP_RSA", "RSA operation fail - bootloader"),
        0x1A => ("BL_ERR_CCP_PASSTHR", "CCP Passthrough operation failed"),
        0x1B => ("BL_ERR_CCP_AES", "AES operation fail"),
        0x1C => ("BL_ERR_STATE_SAVE", "CCP state save failed"),
        0x1D => ("BL_ERR_STATE_RESTORE", "CCP state restore failed"),
        0x1E => ("BL_ERR_SHA", "SHA256/384 operation fail"),
        0x1F => ("BL_ERR_ZLIB", "ZLib Decompression operation fail"),
        0x20 => ("BL_ERR_HMAC_SHA", "HMAC-SHA256/384 operation fail"),
        0x21 => {
            ("BL_ERR_INVALID_BOOT_SOURCE", "Boot source not recognized by PSP")
        }
        0x22 => ("BL_ERR_DIR_ENTRY_NOT_FOUND", "PSP directory entry not found"),
        0x23 => {
            ("BL_ERR_SPIROM_WRITE_FAIL", "PSP failed to set write enable latch")
        }
        0x24 => {
            ("BL_ERR_SPIROM_BUSY_TIMEOUT", "PSP timed out waiting for spirom")
        }
        0x25 => ("BL_ERR_CANNOT_FIND_BIOS_DIR", "Cannot find BIOS directory"),
        0x26 => ("BL_ERR_SPIROM_SIZE", "SpiRom is not valid"),
        0x27 => (
            "BL_ERR_SECURITY_STATE_DIFF",
            "Slave die has different security state from master",
        ),
        0x28 => ("BL_ERR_SMI_INIT_ERROR", "SMI interface init failure"),
        0x29 => ("BL_ERR_SMI_GENERIC", "SMI interface generic error"),
        0x2A => (
            "BL_ERR_INVALID_DIE_ID",
            "Invalid die ID executes MCM related function",
        ),
        0x2B => (
            "BL_ERR_INVALID_MCM_CONFIG",
            "Invalid MCM configuration table from bootrom",
        ),
        0x2C => ("BL_ERR_DETECT_BOOT_MODE", "Valid boot mode wasn't detected"),
        0x2D => ("BL_ERR_NVSTORAGE_INIT_FAILURE", "NVStorage init failure"),
        0x2E => ("BL_ERR_NVSTORAGE_GENERIC", "NVStorage generic error"),
        0x2F => ("BL_ERR_MCM_MORE_DATA", "MCM: slave has more data to send"),
        0x30 => ("BL_ERR_MCM_DATA_LENGTH", "MCM: data size exceeds 32B"),
        0x31 => ("BL_ERR_MCM_INVALID_ID", "Invalid client id for SVC MCM call"),
        0x32 => (
            "BL_ERR_MCM_INVALID_STATE",
            "MCM slave status register contains bad bits",
        ),
        0x33 => ("BL_ERR_MCM_NO_SLAVES", "MCM call in single die environment"),
        0x34 => {
            ("BL_ERR_PSP_SECURE_MAP", "PSP secure mapped to invalid segment")
        }
        0x35 => (
            "BL_ERR_NO_PHY_CORES_PRESENT",
            "No physical x86 cores found on die",
        ),
        0x36 => {
            ("BL_ERR_SECURE_OS_INSUF_SRAM", "Insufficient space for secure OS")
        }
        0x37 => (
            "BL_ERR_UNSUP_SYSHUB_TARGET_TYPE",
            "SYSHUB mapping memory target type not supported",
        ),
        0x38 => (
            "BL_ERR_UNMAP_PSP_SECURE_REGION",
            "Attempt to unmap permanent TLB to PSP secure region",
        ),
        0x39 => {
            ("BL_ERR_SMNMAP_FAILED", "Unable to map SMN address to AXI space")
        }
        0x3A => (
            "BL_ERR_SYSHUBMAP_FAILED",
            "Unable to map SYSHUB address to AXI space",
        ),
        0x3B => (
            "BL_ERR_CORECONFIG_COUNT_MISMATCH",
            "CCX/core count from bootrom inconsistent",
        ),
        0x3C => (
            "BL_ERR_UNCOMP_IMAGE_SIZE_MISMATCH",
            "Uncompressed image size mismatch",
        ),
        0x3D => (
            "BL_ERR_UNSUPPORTED_COMP_OPTION",
            "Compressed option used where not supported",
        ),
        0x3E => ("BL_ERR_FUSE_INFO", "Fuse info on all dies don't match"),
        0x3F => {
            ("BL_ERR_PSP_SMU_MSG_FAIL", "PSP->SMU message; SMU reported error")
        }
        0x40 => (
            "BL_ERR_POST_X86_RELEASE_TEST_FAIL",
            "RunPostX86ReleaseUnitTests failed",
        ),
        0x41 => {
            ("BL_ERR_PSP_SMU_INTERFACE", "PSP to SMU interface not available")
        }
        0x42 => {
            ("BL_ERR_TIMER_PARAM_OVERFLOW", "Timer wait parameter too large")
        }
        0x43 => {
            ("BL_ERR_TEST_HARNESS_MODULE", "Test harness module reported error")
        }
        0x44 => (
            "BL_ERR_VMG_INVALID_COMMAND",
            "x86 C2PMSG_0 interrupt with invalid command",
        ),
        0x45 => (
            "BL_ERR_BIOS_DIR_COOKIE_MISMATCH",
            "Failed to read BIOS Directory from SPI",
        ),
        0x46 => ("BL_ERR_SPL_LOOKUP", "Failed to find FW entry in SPL Table"),
        0x47 => (
            "BL_ERR_COMBO_BIOS_HEADER_MISMATCH",
            "Failed to read combo BIOS header",
        ),
        0x48 => ("BL_ERR_INVALID_SPL_VERSION", "SPL version mismatch"),
        0x49 => (
            "BL_ERR_LOAD_VALIDATE_APOB",
            "Error in Validate/Load AGESA APOB SVC call",
        ),
        0x4A => (
            "BL_ERR_WAIT_FOR_RESET_ASSERTION",
            "Correct fuse bits for DIAG_BL not set",
        ),
        0x4B => (
            "BL_ERR_UMC_NOT_INIT_BY_AGESA",
            "UmcProgramKeys() not called by AGESA",
        ),
        0x4C => (
            "BL_ERR_WHITE_LISTING",
            "Unconditional Unlock serial number failure",
        ),
        0x4D => (
            "BL_ERR_SYSHUBIF_REG_MISMATCH",
            "Syshub register readback mismatch",
        ),
        0x4E => (
            "BL_ERR_SECURE_FUSE_FAMILY_ID",
            "Family ID in MP0_SFUSE_SEC[7:3] not correct",
        ),
        0x4F => (
            "BL_ERR_NOT_GLOBAL_MASTER",
            "Operation can only be performed by GM",
        ),
        0x50 => (
            "BL_ERR_SMB_TIMEOUT_ACQR_HOST_SEMA",
            "Failed to acquire SMB host controller semaphore",
        ),
        0x51 => (
            "BL_ERR_SMB_TIMEOUT_WAIT_HOST_IDLE",
            "Timed out waiting for host idle",
        ),
        0x52 => (
            "BL_ERR_SMB_TIMEOUT_WAIT_SLAVE_IDLE",
            "Timed out waiting for slave idle",
        ),
        0x53 => {
            ("BL_ERR_SMB_HOST_BUSY", "Unable to kill current host transaction")
        }
        0x54 => (
            "BL_ERR_SMB_DEVICE_ERROR",
            "Illegal command, Unclaimed cycle, or Host timeout",
        ),
        0x55 => {
            ("BL_ERR_SMB_BUS_COLLISION", "SMBus transaction collision detected")
        }
        0x56 => (
            "BL_ERR_SMB_TRANSACTION_FAILED",
            "Transaction failed to start or complete",
        ),
        0x57 => (
            "BL_ERR_SMB_UNSOLICITED_INTR_RX",
            "Unsolicited SMBus interrupt received",
        ),
        0x58 => {
            ("BL_ERR_PSP_SMU_UNSUPPORTED_MSG", "Unsupported PSP-SMU message")
        }
        0x59 => {
            ("BL_ERR_PSP_SMU_CORRUPTED_TXFR", "Data corruption on SMU response")
        }
        0x5A => (
            "BL_ERR_MCM_STEADY_UNIT_TEST_FAILED",
            "MCM steady-state unit test failed",
        ),
        0x5B => ("BL_ERR_S3_ENTER_FAILED", "S3 Enter failed"),
        0x5C => (
            "BL_ERR_PSP_SMU_RESERVED_NOT_SET",
            "AGESA BL did not set PSP SMU reserved addresses",
        ),
        0x5D => (
            "BL_ERR_PSP_SMU_RESERVED_INVALID",
            "Reserved PSP/SMU memory region invalid",
        ),
        0x5E => ("BL_ERR_UNFUSED_PART", "CcxSecBisiEn not set in fuse RAM"),
        0x5F => ("BL_ERR_UNIT_TEST_UNEXPECTED_RESULT", "Unexpected result"),
        0x60 => ("BL_ERR_VMG_STORAGE_INIT_FAILED", "VMG Storage Init failed"),
        0x61 => ("BL_ERR_MBEDTLS_USER_APP", "Failure in mbedTLS user app"),
        0x62 => (
            "BL_ERR_FUSE_SMN_MAPPING_FAILED",
            "Error SMN mapping fuse register",
        ),
        0x63 => (
            "BL_ERR_FUSE_BURN_FAILED_SOC",
            "Fuse burn failed (internal SOC error)",
        ),
        0x64 => ("BL_ERR_FUSE_SENSE_TIMEOUT", "Fuse sense operation timed out"),
        0x65 => ("BL_ERR_FUSE_BURN_FAILED_TIMEOUT", "Fuse burn timed out"),
        0x66 => (
            "BL_ERR_PMU_FW_KEY",
            "PMU FW public key certificate loading/auth fails",
        ),
        0x67 => ("BL_ERR_FUSE_FW_ID_REVOKED", "PSP FW was revoked"),
        0x68 => {
            ("BL_ERR_PLATFORM_ID", "Platform model/vendor id fuse mismatch")
        }
        0x69 => ("BL_ERR_BIOS_KEY_REV_ID", "BIOS OEM public key revoked"),
        0x6A => (
            "BL_ERR_PSP_LV2_HEADER_NOT_MATCH",
            "PSP level 2 directory mismatch",
        ),
        0x6B => (
            "BL_ERR_BIOS_LV2_HEADER_NOT_MATCH",
            "BIOS level 2 directory mismatch",
        ),
        0x6C => ("BL_ERR_RESET_IMAGE_NOT_FOUND", "Reset image not found"),
        0x6D => ("BL_ERR_CCP_INIT", "CCP HAL initialization failed"),
        0x6E => ("BL_ERR_NVRAM_DRAM_FAIL", "Failure to copy NVRAM to DRAM"),
        0x6F => ("BL_ERR_INVALID_KEY_USAGE_FLAG", "Invalid key usage flag"),
        0x70 => ("BL_ERR_UNEXPECTED_FUSE_SET", "Unexpected fuse set"),
        0x71 => (
            "BL_ERR_RSMU_SECURITY_VIOLATION",
            "RSMU signaled security violation",
        ),
        0x72 => (
            "BL_ERR_WAFL_PCS_PROGRAMMING",
            "Error programming WAFL PCS registers",
        ),
        0x73 => {
            ("BL_ERR_WAFL_SET_THRESHOLD", "Error setting WAFL PCS threshold")
        }
        0x74 => ("BL_ERR_LOAD_OEMTRUSTLET", "Error loading OEM trustlets"),
        0x75 => (
            "BL_ERR_RECOVERY_MODE_SYNC",
            "Recovery mode not sync'd across all dies",
        ),
        0x76 => ("BL_ERR_WAFL_UNCORRECTABLE", "Uncorrectable WAFL error"),
        0x77 => ("BL_ERR_MP1_FATAL", "Fatal MP1 error"),
        0x78 => ("BL_ERR_BIOS_RTM_SIG_MISSING", "Failed to find OEM signature"),
        0x79 => ("BL_ERR_BIOS_COPY", "Error copying BIOS to DRAM"),
        0x7A => {
            ("BL_ERR_BIOS_VALIDATION", "Error validating BIOS image signature")
        }
        0x7B => ("BL_ERR_OEM_KEY_INVALID", "OEM Key validation failed"),
        0x7C => (
            "BL_ERR_PLATFORM_BINDING",
            "Platform Vendor/Model ID binding violation",
        ),
        0x7D => (
            "BL_ERR_BIOS_BOOT_FROM_SPI",
            "BIOS boot from SPI-ROM unsupported for PSB",
        ),
        0x7E => (
            "BL_ERR_FUSE_ALREADY_BLOWN",
            "Fuse already blown, reblow will cause ASIC malfunction",
        ),
        0x7F => (
            "BL_ERR_FUSE_ERROR_BLOWNFUSE",
            "Error with actual fusing operation",
        ),
        0x80 => ("BL_ERR_FUSE_INFO_P1", "(P1 socket) Error reading fuse info"),
        0x81 => (
            "BL_ERR_PLATFORM_BINDING_P1",
            "(P1 socket) Platform Vendor/Model ID binding violation",
        ),
        0x82 => {
            ("BL_ERR_FUSE_ALREADY_BLOWN_P1", "(P1 socket) Fuse already blown")
        }
        0x83 => (
            "BL_ERR_FUSE_ERROR_BLOWNFUSE_P1",
            "(P1 socket) Error with fusing operation",
        ),
        0x84 => {
            ("BL_ERR_SEV_ROLLBACK_DETECTED", "SEV FW Rollback attempt detected")
        }
        0x85 => (
            "BL_ERR_SEV_DOWNLOADFW_BROADCAST_FAIL",
            "SEV download FW broadcast failed",
        ),
        0x86 => (
            "BL_ERR_ERROR_INJECTION_NOT_ENABLED",
            "AGESA error injection failure",
        ),
        0x87 => ("BL_ERR_TWIX_UNCORRECTABLE", "Uncorrectable TWIX error"),
        0x88 => {
            ("BL_ERR_TWIX_PROGRAMMING", "Error programming TWIX PCS registers")
        }
        0x89 => {
            ("BL_ERR_TWIX_SET_THRESHOLD", "Error setting TWIX PCS threshold")
        }
        0x8A => ("BL_ERR_CCP_QUEUE_FULL", "SW CCP queue full"),
        0x8B => ("BL_ERR_CCP_CMD_ERROR", "CCP command syntax error"),
        0x8C => ("BL_ERR_CCP_CMD_NOTSCHEDULED", "Command not yet scheduled"),
        0x8D => (
            "BL_ERR_CCP_CMD_BEINGWORKEDON",
            "Command scheduled and being worked on",
        ),
        0x8E => (
            "BL_ERR_DXIO_PHY_SRAM_FW_KEY",
            "DXIO PHY SRAM public key cert loading/auth fails",
        ),
        0x8F => {
            ("BL_ERR_FTPMSIZE_EXCEED_LIMIT", "fTPM binary size exceeds limit")
        }
        0x90 => (
            "BL_ERR_TWIX_LINK_NOT_TRAINED",
            "TWIX link for CCD not trained (fatal)",
        ),
        0x91 => (
            "BL_ERR_MCM_SS_CHECK_FAILED",
            "Security check failed (dies in different security states)",
        ),
        0x92 => (
            "BL_ERR_FWTYPE_MISMATCH",
            "FW type mismatch (requested vs embedded header)",
        ),
        0x93 => (
            "BL_ERR_SVC_CALL_ADDR_VIOLATION",
            "SVC call input parameter address violation",
        ),
        0x94 => {
            ("BL_ERR_FCL_MISMATCH", "Firmware Compatibility Level mismatch")
        }
        0x95 => ("BL_ERR_ESPI_SLAVE_TIMEOUT", "Timeout in eSPI slave device"),
        0x96 => ("BL_ERR_INVALID_IDEVID", "IDEVID certificate is invalid"),
        0x97 => ("BL_ERR_INVALID_MODULE_HEADER", "Invalid header version"),
        0x98 => (
            "BL_ERR_INVALID_MEASUREMENT_ALGORITHM",
            "Invalid or deprecated SHA algorithm",
        ),
        0x99 => {
            ("BL_ERR_KNOLL_KEY_DERIV", "Error during Knoll/Prom key derivation")
        }
        0x9A => {
            ("BL_ERR_CCP_NULL_PTR", "Null pointer passed to Crypto function")
        }
        0x9B => (
            "BL_ERR_PSP_SMU_UNKNOWN_MSG_FAIL",
            "SMU reports Unknown command (non-blocking)",
        ),
        0x9C => {
            ("BL_ERR_KNOLL_INVALID_RESPONSE", "Knoll returned invalid response")
        }
        0x9D => {
            ("BL_ERR_KNOLL_SEND_CMD_FAILED", "Failed in Knoll Send Command")
        }
        0x9E => {
            ("BL_ERR_KNOLL_TEST_FAILED", "No Knoll device found (MAC verify)")
        }
        0x9F => {
            ("BL_ERR_POSTCODE_MAX_VALUE", "Maximum allowable error post code")
        }
        // Progress/Success codes 0xA0-0xFF
        0xA0 => ("BL_SUCCESS_C_MAIN", "Successfully entered C Main"),
        0xA1 => {
            ("BL_SUCCESS_P2PMBOX_INIT", "Master initialized C2P / slave waited")
        }
        0xA2 => ("BL_SUCCESS_DERIVE_HMAC_KEY", "HMAC key derived"),
        0xA3 => (
            "BL_SUCCESS_DETECT_BOOT_MODE",
            "Boot Mode detected and sent to slaves",
        ),
        0xA4 => ("BL_SUCCESS_SPI_INIT", "SpiRom initialized"),
        0xA5 => (
            "BL_SUCCESS_COPY_BIOS_DIRECTORY",
            "BIOS Directory read from SPI to SRAM",
        ),
        0xA6 => ("BL_SUCCESS_CHECK_EARLY_UNLOCK", "Early unlock check"),
        0xA7 => ("BL_SUCCESS_DERIVE_INLINE_AES_KEY", "Inline AES key derived"),
        0xA8 => (
            "BL_SUCCESS_INLINE_AES_KEY_PROGRAM",
            "Inline-AES key programming done",
        ),
        0xA9 => (
            "BL_SUCCESS_INLINE_AES_KEY_WRAPPER",
            "Inline-AES key wrapper derivation done",
        ),
        0xAA => ("BL_SUCCESS_IP_CONFIG", "Loaded HW IP configuration values"),
        0xAB => ("BL_SUCCESS_MBAT_PROGRAMMING", "MBAT table programmed"),
        0xAC => ("BL_SUCCESS_LOAD_SMU", "SMU FW loaded"),
        0xAD => ("BL_SUCCESS_SET_RECOVERY_MODE", "Entering Recovery Mode"),
        0xAE => {
            ("BL_SUCCESS_USER_MODE_TEST_UAPP", "User mode test Uapp completed")
        }
        0xAF => ("BL_SUCCESS_START_AGESA", "Loaded Agesa0 from SpiRom"),
        0xB0 => ("BL_SUCCESS_FINISHED_AGESA", "AGESA phase completed"),
        0xB1 => {
            ("BL_SUCCESS_POST_DRAM_TESTS", "Post DRAM training tests completed")
        }
        0xB2 => {
            ("BL_SUCCESS_IDEVID_VALIDATION", "IDEVID validation successful")
        }
        0xB3 => (
            "BL_SUCCESS_BYPASS_IDEVID_CHECK",
            "IDEVID validation failed but bypassed (unsecure)",
        ),
        0xB4 => (
            "BL_SUCCESS_RUN_SECURITY_GASKET",
            "Security Gasket binary validated and run",
        ),
        0xB5 => (
            "BL_SUCCESS_UMC_SECURITY_INIT",
            "UMC Keys generated and programmed",
        ),
        0xB6 => (
            "BL_SUCCESS_STORE_WRAPPED_KEY",
            "Inline AES key wrapper stored in DRAM",
        ),
        0xB7 => (
            "BL_SUCCESS_VALIDATED_OEM_KEY",
            "FW Validation step completed (OEM key)",
        ),
        0xB8 => (
            "BL_SUCCESS_VALIDATED_BIOS_RST",
            "FW Validation step completed (BIOS RST)",
        ),
        0xB9 => (
            "BL_SUCCESS_LOADING_BIOS_COMPONENTS",
            "BIOS copy from SPI to DRAM complete",
        ),
        0xBA => {
            ("BL_SUCCESS_VALIDATED_BIOS", "FW Validation step completed (BIOS)")
        }
        0xBB => (
            "BL_SUCCESS_BIOS_LOAD_COMPLETE",
            "BIOS load process fully complete",
        ),
        0xBC => ("BL_SUCCESS_RELEASE_X86", "x86 released"),
        0xBD => ("BL_SUCCESS_NORMAL_UNLOCK", "Early Secure Debug completed"),
        0xBE => {
            ("BL_SUCCESS_GET_VERSION_COMMAND", "GetFWVersion command completed")
        }
        0xBF => ("BL_SUCCESS_SMI_INFO_COMMAND", "SMIInfo command completed"),
        0xC0 => ("BL_SUCCESS_ENTER_WARM_BOOT", "Entered WarmBootResume()"),
        0xC1 => (
            "BL_SUCCESS_COPIED_SECURE_OS_SRAM",
            "SecureOS image copied to SRAM",
        ),
        0xC2 => (
            "BL_SUCCESS_COPIED_TRUSTLETS_DRAM",
            "Trustlets copied to PSP Secure Memory",
        ),
        0xC3 => {
            ("BL_SUCCESS_JUMPING_TO_SECURE_OS", "About to jump to Secure OS")
        }
        0xC4 => (
            "BL_SUCCESS_RESTORED_CCP_STATE",
            "CCP and UMC state restored on S3 resume",
        ),
        0xC5 => (
            "BL_SUCCESS_WARM_MB_SRAMHMAC_PASS",
            "PSP SRAM HMAC validated by Mini BL",
        ),
        0xC6 => (
            "BL_SUCCESS_WARM_MB_TRANSFER2OS",
            "About to jump to t-base in Mini BL",
        ),
        0xC7 => (
            "BL_SUCCESS_VMG_ECDH_UNIT_TEST_START",
            "VMG ECDH unit test started",
        ),
        0xC8 => {
            ("BL_SUCCESS_VMG_ECDH_UNIT_TEST_PASS", "VMG ECDH unit test passed")
        }
        0xC9 => (
            "BL_SUCCESS_VMG_ECC_CDH_TEST_START",
            "VMG ECC CDH unit test started",
        ),
        0xCA => {
            ("BL_SUCCESS_VMG_ECC_CDH_TEST_PASS", "VMG ECC CDH unit test passed")
        }
        0xCB => (
            "BL_SUCCESS_VMG_KDF_TEST_START",
            "VMG KDF-CTR HMAC unit test started",
        ),
        0xCC => (
            "BL_SUCCESS_VMG_KDF_TEST_PASS",
            "VMG KDF-CTR HMAC unit test passed",
        ),
        0xCD => {
            ("BL_SUCCESS_VMG_LAUNCH_TEST_START", "VMG LAUNCH_* test started")
        }
        0xCE => ("BL_SUCCESS_VMG_LAUNCH_TEST_PASS", "VMG LAUNCH_* test passed"),
        0xCF => (
            "BL_SUCCESS_MP1_RESET_COMPLETE",
            "MP1 out of reset, executing SMUFW",
        ),
        0xD0 => (
            "BL_SUCCESS_PSP_SMU_RESERVED_PROG",
            "PSP and SMU Reserved Addresses correct",
        ),
        0xD1 => {
            ("BL_SUCCESS_PSP_STEADY_STATE", "Reached steady-state WFI loop")
        }
        0xD2 => ("BL_SUCCESS_WDT_1_COUNTER_EXPIRED", "WDT Stage 1 Expiry"),
        0xD3 => {
            ("BL_SUCCESS_KNOLL_NONCE_COMPLETE", "32-byte RandOut from Knoll")
        }
        0xD4 => ("BL_SUCCESS_KNOLL_MAC_COMPLETE", "32-byte MAC from Knoll"),
        0xD5 => ("BL_SUCCESS_KNOLL_VERIFIED", "Knoll device verified"),
        0xD6 => (
            "BL_SUCCESS_CNLI_SECURITY_INIT",
            "CNLI Keys generated and programmed",
        ),
        0xD7 => (
            "BL_RECOVERY_TRUSTLET_VALIDATE_FAIL",
            "Recovery: trustlet validation fail",
        ),
        0xD8 => {
            ("BL_RECOVERY_OS_VALIDATE_FAIL", "Recovery: OS validation fail")
        }
        0xD9 => (
            "BL_RECOVERY_OEM_PUBLIC_KEY_FAIL",
            "Recovery: OEM public key not found",
        ),
        0xDA => {
            ("BL_RECOVERY_HEADER_CORRUPTION", "Recovery: header corruption")
        }
        0xDB => {
            ("BL_ERR_SECURE_UNLOCK_FAIL", "Secure unlock fail (non-blocking)")
        }
        0xDC => (
            "BL_SUCCESS_SRAM_IMAGE_ALREADY_LOADED",
            "FW image already loaded in SRAM",
        ),
        0xE0 => ("BL_SUCCESS_SECURE_UNLOCK_RETURN", "Unlock return"),
        0xE2 => (
            "BL_SUCCESS_TRIGGER_SYSTEM_RESET",
            "Token expiration reset triggered",
        ),
        0xE3 => (
            "BL_SUCCESS_VALIDATED_DXIO_PHY_FW_KEY",
            "DXIO PHY SRAM FW key validated",
        ),
        0xE4 => ("BL_SUCCESS_MP1_SRAM_LOAD", "MP1 firmware loaded to SRAM"),
        0xE5 => ("BL_SUCCESS_MP1_SRAM_READ", "MP1 SRAM read successfully"),
        0xE6 => ("BL_SUCCESS_MP1_RESET_DONE", "MP1 reset successfully"),
        0xE7 => ("BL_SUCCESS_DF_INIT", "DF init done (without AGESA)"),
        0xE8 => ("BL_SUCCESS_UMC_INIT", "UMC init done (without AGESA)"),
        0xE9 => ("BL_SUCCESS_LX6_ROM_READY", "LX6 Boot ROM code ready"),
        0xEA => ("BL_SUCCESS_LX6_ASSERT_RESET", "LX6 reset asserted"),
        0xEB => ("BL_SUCCESS_LX6_SRAM_LOAD", "LX6 loaded to SRAM"),
        0xEC => {
            ("BL_SUCCESS_LX6_RESET_VECTOR_SEL", "LX6 reset vector set to SRAM")
        }
        0xED => ("BL_SUCCESS_LX6_DEASSERT_RESET", "LX6 reset de-asserted"),
        0xEE => ("BL_SUCCESS_LX6_FW_READY", "LX6 firmware running and ready"),
        0xEF => ("BL_SUCCESS_S3_IMAGE_LOAD_DONE", "S3 image loaded"),
        0xF0 => (
            "BL_SUCCESS_2K4K_KEY_VERIFY",
            "Verified signed image using 4K/2K key",
        ),
        0xF1 => {
            ("BL_SUCCESS_MULTI_SOCKET_BOOT", "Multi-socket boot identified")
        }
        0xF2 => (
            "BL_SUCCESS_SECURITY_POLICY_CHECK",
            "Security Policy check successful",
        ),
        0xF3 => ("BL_SUCCESS_SS3", "SS3 loaded"),
        0xF4 => ("BL_SUCCESS_FTPM", "fTPM Driver loaded"),
        0xF5 => ("BL_SUCCESS_SYS_DRV", "sys_drv loaded"),
        0xF6 => ("BL_SUCCESS_SOS", "Secure OS loaded"),
        0xF7 => (
            "BL_SUCCESS_CONTROL_TO_SOS",
            "About to transfer control to secureOS",
        ),
        0xFF => ("BL_SUCCESS_BOOT_DONE", "Bootloader sequence finished"),
        _ => ("(unknown)", "Unknown bootloader status code"),
    }
}

fn look_up_abl(code: u32) -> Option<(&'static str, &'static str)> {
    Some(match code {
        // Db Errors
        0xEA000ACE => ("TpAcgDbErrorStart", "ApcbConfgGet DbError start"),
        0xEA000ACF => ("TpAcgDbErrorEnd", "ApcbConfgGet DbError end"),

        // ABL L0 Test Points
        0xEA00ABC1 => ("TpABL0Code001", "ABL L0 Test Point 001"),
        0xEA00ABC2 => ("TpABL0Code002", "ABL L0 Test Point 002"),
        0xEA00ABC3 => ("TpABL0Code003", "ABL L0 Test Point 003"),
        0xEA00ABC4 => ("TpABL0Code004", "ABL L0 Test Point 004"),
        0xEA00ABC5 => ("TpABL0Code005", "ABL L0 Test Point 005"),
        0xEA00ABC6 => ("TpABL0Code006", "ABL L0 Test Point 006"),
        0xEA00ABC7 => ("TpABL0Code007", "ABL L0 Test Point 007"),
        0xEA00ABC8 => ("TpABL0Code008", "ABL L0 Test Point 008"),
        0xEA00ABC9 => ("TpABL0Code009", "ABL L0 Test Point 009"),
        0xEA00ABCA => ("TpABL0Code00A", "ABL L0 Test Point 00A"),
        0xEA00ABCB => ("TpABL0Code00B", "ABL L0 Test Point 00B"),
        0xEA00ABCC => ("TpABL0Code00C", "ABL L0 Test Point 00C"),
        0xEA00ABCD => ("TpABL0Code00D", "ABL L0 Test Point 00D"),
        0xEA00ABCE => ("TpABL0Code00E", "ABL L0 Test Point 00E"),
        0xEA00ABCF => ("TpABL0Code00F", "ABL L0 Test Point 00F"),

        // ABL L15 Test Points
        0xEA00ABE1 => ("TpABL15Code001", "ABL L15 Test Point 001"),
        0xEA00ABE2 => ("TpABL15Code002", "ABL L15 Test Point 002"),
        0xEA00ABE3 => ("TpABL15Code003", "ABL L15 Test Point 003"),
        0xEA00ABE4 => ("TpABL15Code004", "ABL L15 Test Point 004"),
        0xEA00ABE5 => ("TpABL15Code005", "ABL L15 Test Point 005"),
        0xEA00ABE6 => ("TpABL15Code006", "ABL L15 Test Point 006"),
        0xEA00ABE7 => ("TpABL15Code007", "ABL L15 Test Point 007"),
        0xEA00ABE8 => ("TpABL15Code008", "ABL L15 Test Point 008"),
        0xEA00ABE9 => ("TpABL15Code009", "ABL L15 Test Point 009"),
        0xEA00ABEA => ("TpABL15Code010", "ABL L15 Test Point 010"),
        0xEA00ABEB => ("TpABL15Code011", "ABL L15 Test Point 011"),
        0xEA00ABEC => ("TpABL15Code012", "ABL L15 Test Point 012"),
        0xEA00ABED => ("TpABL15Code013", "ABL L15 Test Point 013"),
        0xEA00ABEE => ("TpABL15Code014", "ABL L15 Test Point 014"),
        0xEA00ABEF => ("TpABL15Code015", "ABL L15 Test Point 015"),
        0xEA00ABF0 => ("TpABL15Code016", "ABL L15 Test Point 016"),
        0xEA00ABF1 => ("TpABL15Code017", "ABL L15 Test Point 017"),
        0xEA00ABF2 => ("TpABL15Code018", "ABL L15 Test Point 018"),
        0xEA00ABF3 => ("TpABL15Code019", "ABL L15 Test Point 019"),
        0xEA00ABF4 => ("TpABL15Code020", "ABL L15 Test Point 020"),

        // Memory & Overclock Errors
        0xEA00BAAB => (
            "TpApcbMemOverclockRecoveryError",
            "Memory Overclock recovery Fail",
        ),
        0xEA00BAAC => {
            ("TpAblMemoryOverclockErrorRRWText", "Memory Overclock RRW Text")
        }
        0xEA00BAAD => ("TpMemEmulationError", "Memory Emulation Fail"),
        0xEA00E2CF => (
            "TpAblErrorMemOverclockErrorRrwTestResults",
            "Over Clock RRW Test Results Error",
        ),

        // Processor Test Points (Memory/PMU)
        0xEA00E001 => (
            "TpProcMemBeforeMemDataInit",
            "Memory structure initialization (Public interface)",
        ),
        0xEA00E002 => (
            "TpProcMemBeforeSpdProcessing",
            "SPD Data processing (Public interface)",
        ),
        0xEA00E003 => (
            "TpProcMemAmdMemAutoPhase1",
            "Memory configuration Phase 1 (Public interface)",
        ),
        0xEA00E004 => ("TpProcMemDramInit", "DRAM initialization"),
        0xEA00E005 => ("TpProcMemSPDChecking", "SPD Checking"),
        0xEA00E006 => ("TpProcMemModeChecking", "Mode Checking"),
        0xEA00E007 => {
            ("TpProcMemSpeedTclConfig", "Speed and TCL configuration")
        }
        0xEA00E008 => ("TpProcMemSpdTiming", "SPD Timing"),
        0xEA00E009 => ("TpProcMemDramMapping", "DRAM Mapping"),
        0xEA00E00A => {
            ("TpProcMemPlatformSpecificConfig", "Platform Specific Config")
        }
        0xEA00E00B => ("TPProcMemPhyCompensation", "ProcMemPhyCompensation"),
        0xEA00E00C => ("TpProcMemStartDcts", "Start DCTs"),
        0xEA00E00D => {
            ("TpProcMemBeforeDramInit", "Before DRAM Init (Public interface)")
        }
        0xEA00E00E => ("TpProcMemPhyFenceTraining", "Phy Fence Training"),
        0xEA00E00F => ("TpProcMemSynchronizeDcts", "Synchronize DCTs"),
        0xEA00E010 => ("TpProcMemSystemMemoryMapping", "System Memory Mapping"),
        0xEA00E011 => ("TpProcMemMtrrConfiguration", "MTRR Configuration"),
        0xEA00E012 => ("TpProcMemDramTraining", "DRAM Training"),
        0xEA00E013 => (
            "TpProcMemBeforeAnyTraining",
            "Before Any Training (Public interface)",
        ),
        0xEA00E014 => {
            ("TpProcMemPmuBeforeFirmwareLoad", "PMU - Before Firmware load")
        }
        0xEA00E015 => {
            ("TpProcMemPmuAfterFirmwareLoad", "PMU - After Firmware load")
        }
        0xEA00E016 => {
            ("TpProcMemPmuPopulateSramTimings", "PMU Populate SRAM Timing")
        }
        0xEA00E017 => {
            ("TpProcMemPmuPopulateSramConfig", "PMU Populate SRAM Config")
        }
        0xEA00E018 => {
            ("TpProcMemPmuWriteSramMsgBlock", "PMU Write SRAM Msg Block")
        }
        0xEA00E019 => {
            ("TpProcMemPmuWaitForPhyCalComplete", "Wait for Phy Cal Complete")
        }
        0xEA00E01A => ("TpProcMemPmuPhyCalComplete", "Phy Cal Complete"),
        0xEA00E01B => ("TpProcMemPmuStart", "PMU Start"),
        0xEA00E01C => ("TpProcMemPmuStarted", "PMU Started"),
        0xEA00E01D => {
            ("TpProcMemPmuWaitingForComplete", "PMU Waiting for Complete")
        }
        0xEA00E01E => ("TpProcMemPmuStageDevInit", "PMU Stage Dev Init"),
        0xEA00E01F => {
            ("TpProcMemPmuStageTrainWrLvl", "PMU Stage Training Wr Lvl")
        }
        0xEA00E020 => {
            ("TpProcMemPmuStageTrainRxEn", "PMU Stage Training Rx En")
        }
        0xEA00E021 => {
            ("TpProcMemPmuStageTrainRdDqs1D", "PMU Stage Training Rd Dqs 1D")
        }
        0xEA00E022 => {
            ("TpProcMemPmuStageTrainRd2D", "PMU Stage Training Rd 2D")
        }
        0xEA00E023 => {
            ("TpProcMemPmuStageTrainWr2D", "PMU Stage Training Wr 2D")
        }
        0xEA00E024 => ("TpProcMemPmuStagePMUQEmpty", "PMU Queue Empty"),
        0xEA00E025 => ("TpProcMemPmuUSMsgStart", "PMU US message Start"),
        0xEA00E026 => ("TpProcMemPmuUSMsgEnd", "PMU US message End"),
        0xEA00E027 => ("TpProcMemPmuComplete", "PMU Complete"),
        0xEA00E028 => ("TpProcMemAfterPmuTraining", "After PMU Training"),
        0xEA00E029 => ("TpProcMemBeforeDisablePmu", "Before Disable PMU"),
        0xEA00E02A => ("TpProcMemTransmitDqsTraining", "Transmit DQS Training"),
        0xEA00E02B => ("TpProcMemTxDqStartSweep", "Start write sweep"),
        0xEA00E02C => ("TpProcMemTxDqSetDelay", "Set Transmit DQ delay"),
        0xEA00E02D => ("TpProcMemTxDqWritePattern", "Write test pattern"),
        0xEA00E02E => ("TpProcMemTxDqReadPattern", "Read test pattern"),
        0xEA00E02F => ("TpProcMemTxDqTestPattern", "Compare test pattern"),
        0xEA00E030 => ("TpProcMemTxDqResults", "Update results"),
        0xEA00E031 => ("TpProcMemTxDqFindWindow", "Start find passing window"),
        0xEA00E032 => {
            ("TpProcMemMaxRdLatencyTraining", "Max Rd Latency Training")
        }
        0xEA00E033 => ("TpProcMemMaxRdLatStartSweep", "Max Rd Lat Start sweep"),
        0xEA00E034 => ("TpProcMemMaxRdLatSetDelay", "Max Rd Lat Set delay"),
        0xEA00E035 => {
            ("TpProcMemMaxRdLatWritePattern", "Max Rd Lat Write test pattern")
        }
        0xEA00E036 => {
            ("TpProcMemMaxRdLatReadPattern", "Max Rd Lat Read test pattern")
        }
        0xEA00E037 => {
            ("TpProcMemMaxRdLatTestPattern", "Max Rd Lat Compare test pattern")
        }
        0xEA00E038 => ("TpProcMemOnlineSpareInit", "Online Spare init"),
        0xEA00E039 => {
            ("TpProcMemChipSelectInterleaveInit", "Chip Select Interleave Init")
        }
        0xEA00E03A => ("TpProcMemNodeInterleaveInit", "Node Interleave Init"),
        0xEA00E03B => {
            ("TpProcMemChannelInterleaveInit", "Channel Interleave Init")
        }
        0xEA00E03C => ("TpProcMemEccInitialization", "ECC initialization"),
        0xEA00E03D => {
            ("TpProcMemPlatformSpecificInit", "Platform Specific Init")
        }
        0xEA00E03E => {
            ("TpProcMemBeforeAgesaReadSpd", "Before callout AgesaReadSpd")
        }
        0xEA00E03F => {
            ("TpProcMemAfterAgesaReadSpd", "After callout AgesaReadSpd")
        }
        0xEA00E040 => (
            "TpProcMemBeforeAgesaHookBeforeDramInit",
            "Before callout AgesaHookBeforeDramInit",
        ),
        0xEA00E041 => (
            "TpProcMemAfterAgesaHookBeforeDramInit",
            "After callout AgesaHookBeforeDramInit",
        ),
        0xEA00E042 => (
            "TpProcMemBeforeAgesaHookBeforeDQSTraining",
            "Before callout AgesaHookBeforeDQSTraining",
        ),
        0xEA00E043 => (
            "TpProcMemAfterAgesaHookBeforeDQSTraining",
            "After callout AgesaHookBeforeDQSTraining",
        ),
        0xEA00E044 => (
            "TpProcMemBeforeAgesaHookBeforeExitSelfRef",
            "Before callout AgesaHookBeforeExitSelfRef",
        ),
        0xEA00E045 => (
            "TpProcMemAfterAgesaHookBeforeExitSelfRef",
            "After callout AgesaHookBeforeExitSelfRef",
        ),
        0xEA00E046 => ("TpProcMemAfterMemDataInit", "After MemDataInit"),
        0xEA00E047 => ("TpProcMemInitializeMCT", "Before InitializeMCT"),
        0xEA00E048 => ("TpProcMemLvDdr3", "Before LV DDR3"),
        0xEA00E049 => ("TpProcMemInitMCT", "Before InitMCT"),
        0xEA00E04A => ("TpProcMemOtherTiming", "Before OtherTiming"),
        0xEA00E04B => ("TpProcMemUMAMemTyping", "Before UMAMemTyping"),
        0xEA00E04C => ("TpProcMemSetDqsEccTmgs", "Before SetDqsEccTmgs"),
        0xEA00E04D => ("TpProcMemMemClr", "Before MemClr"),
        0xEA00E04E => ("TpProcMemOnDimmThermal", "Before On DIMM Thermal"),
        0xEA00E04F => ("TpProcMemDmi", "Before DMI"),
        0xEA00E050 => ("TpProcMemEnd", "End of phase 3 memory code"),
        0xEA00E080 => ("TpProcMemSendMRS2", "Sending MRS2"),
        0xEA00E081 => ("TpProcMemSendMRS3", "Sending MRS3"),
        0xEA00E082 => ("TpProcMemSendMRS1", "Sending MRS1"),
        0xEA00E083 => ("TpProcMemSendMRS0", "Sending MRS0"),
        0xEA00E084 => {
            ("TpProcMemContinPatternGenRead", "Continuous Pattern Read")
        }
        0xEA00E085 => {
            ("TpProcMemContinPatternGenWrite", "Continuous Pattern Write")
        }
        0xEA00E086 => ("TpProcMem2dRdDqsTraining", "2D RdDqs Training begin"),
        0xEA00E087 => (
            "TpProcMemBefore2dTrainExtVrefChange",
            "Before 2D Training External Vref change",
        ),
        0xEA00E088 => (
            "TpProcMemAfter2dTrainExtVrefChange",
            "After 2D Training External Vref change",
        ),
        0xEA00E089 => {
            ("TpProcMemConfigureDCTForGeneral", "Configure DCT for General use")
        }
        0xEA00E08A => (
            "TpProcMemProcConfigureDCTForTraining",
            "Configure DCT for training",
        ),
        0xEA00E08B => (
            "TpProcMemConfigureDCTNonExplicitSeq",
            "Configure DCT for Non-Explicit",
        ),
        0xEA00E08C => ("TpProcMemSynchronizeChannels", "Sync channels"),
        0xEA00E08D => ("TpProcMemC6StorageAllocation", "Allocate C6 Storage"),
        0xEA00E08E => ("TpProcMemLvDdr4", "Before LV DDR4"),
        0xEA00E08F => ("TpProcMemLvLpddr3", "Before LV LPDDR3"),

        // GNB Early Init
        0xEA00E090 => ("TP0x90", "TP0x90"),
        0xEA00E091 => ("TP0x91", "GNB earlier interface"),
        0xEA00E092 => ("TP0x92", "GNB Early VGA entry"),
        0xEA00E093 => ("TP0x93", "GNB Early VGA exit"),
        0xEA00E094 => ("TP0x94", "GNB Initialization entry"),
        0xEA00E095 => ("TP0x95", "GNB Initialization exit"),
        0xEA00E096 => ("TP0x96", "GNB internal debug code"),
        0xEA00E097 => ("TP0x97", "GNB internal debug code"),
        0xEA00E098 => ("TP0x98", "GNB internal debug code"),
        0xEA00E099 => ("TP0x99", "GNB internal debug code"),
        0xEA00E09A => ("TP0x9A", "GNB internal debug code"),
        0xEA00E09B => ("TP0x9B", "GNB internal debug code"),
        0xEA00E09C => ("TP0x9C", "GNB internal debug code"),
        0xEA00E09D => ("TP0x9D", "GNB internal debug code"),
        0xEA00E09E => ("TP0x9E", "GNB internal debug code"),
        0xEA00E09F => ("TP0x9F", "GNB internal debug code"),
        0xEA00E0A0 => ("TP0xA0", "TP0xA0"),
        0xEA00E0A1 => ("TP0xA1", "GNB internal debug code"),
        0xEA00E0A2 => ("TP0xA2", "GNB internal debug code"),
        0xEA00E0A3 => ("TP0xA3", "GNB internal debug code"),
        0xEA00E0A4 => ("TP0xA4", "GNB internal debug code"),
        0xEA00E0A5 => ("TP0xA5", "GNB internal debug code"),
        0xEA00E0A6 => ("TP0xA6", "GNB internal debug code"),
        0xEA00E0A7 => ("TP0xA7", "GNB internal debug code"),
        0xEA00E0A8 => ("TP0xA8", "GNB internal debug code"),
        0xEA00E0A9 => ("TP0xA9", "GNB internal debug code"),
        0xEA00E0AA => ("TP0xAA", "GNB internal debug code"),
        0xEA00E0AB => ("TP0xAB", "GNB internal debug code"),
        0xEA00E0AC => ("TP0xAC", "GNB internal debug code"),
        0xEA00E0AD => ("TP0xAD", "GNB internal debug code"),
        0xEA00E0AE => ("TP0xAE", "GNB internal debug code"),
        0xEA00E0AF => ("TP0xAF", "GNB internal debug code"),

        0xEA00E0D1 => {
            ("TpProcMemAmdMemAutoPhase2", "ABL 2 memory initialization")
        }
        0xEA00E0D2 => {
            ("TpProcMemAmdMemAutoPhase3", "ABL 3 memory initialization")
        }
        0xEA00E0F9 => ("TpProcMemPmuFailed", "Failed PMU training"),
        0xEA00E0FA => ("TpProcMemPhase1End", "End of phase 1 memory code"),
        0xEA00E0FB => ("TpProcMemPhase2End", "End of phase 2 memory code"),
        0xEA00E104 => ("TpProcMemPhase1bEnd", "End of phase 1b memory code"),
        0xEA00E105 => {
            ("TpProcMemAmdMemAutoPhase1b", "ABL 1b memory initialization")
        }

        // CPU Test Points
        0xEA00E051 => {
            ("TpProcCpuInitAfterTrainingStart", "Entry CPU init after training")
        }
        0xEA00E052 => {
            ("TpProcCpuInitAfterTrainingEnd", "Exit CPU init after training")
        }
        0xEA00E053 => ("TpProcCpuApobInitStart", "Entry CPU APOB data init"),
        0xEA00E054 => ("TpProcCpuApobInitEnd", "Exit CPU APOB data init"),
        0xEA00E055 => {
            ("TpProcCpuOptimizedBootStart", "Entry CPU Optimized boot init")
        }
        0xEA00E056 => {
            ("TpProcCpuOptimizedBootEnd", "Exit CPU Optimized boot init")
        }
        0xEA00E057 => {
            ("TpProcCpuApobCcxEdcInitStart", "Entry CPU APOB EDC info init")
        }
        0xEA00E058 => {
            ("TpProcCpuApobCcxEdcInitEnd", "Exit CPU APOB EDC info init")
        }
        0xEA00E059 => {
            ("TpProcCpuApobCcdMapStart", "Entry CPU APOB CCD map data init")
        }
        0xEA00E05A => {
            ("TpProcCpuApobCcdMapEnd", "Exit CPU APOB CCD map data init")
        }

        // Miscellaneous
        0xEA00EA00 => ("TpAblBegin", "ABL Begin"),
        0xEA00EA01 => ("TpAblEnd", "ABL End"),
        0xEA00EA10 => ("TpAblDebugSync", "ABL Debug Synchronization"),
        0xEA00E0FC => ("TpAbl0Begin", "ABL 0 Begin"),
        0xEA00E0FD => ("TpAbl0End", "ABL 0 End"),
        0xEA00E0FE => ("TpAbl0FatalBegin", "ABL 0 Begin with Fatal Mode"),
        0xEA00E0FF => ("TpAbl0FatalEnd", "ABL 0 End with Fatal Mode"),
        0xEA00E2A0 => ("TpAblErroGeneralAssert", "ABL Error General ASSERT"),
        0xEA00E323 => {
            ("TpAblMbistDefaultRrwTest", "Memory MBIST RRW default test")
        }
        0xEA00E324 => {
            ("TpAblMemoryMbistInterfaceTest", "Memory MBIST Interface test")
        }
        0xEA00E325 => ("TpAblMemoryMbistDataEyeTest", "Memory MBIST DataEye"),
        0xEA00E326 => {
            ("TpAblMemoryPostPackageRepair", "Memory Post Package Repair")
        }
        0xEA00E336 => ("TpAblMemoryHealStart", "Memory Heal BIST Start"),
        0xEA00E337 => ("TpAblMemoryHealEnd", "Memory Heal BIST End"),
        0xEA00E338 => ("TpAblMemoryHealWrite", "Memory Heal BIST Write"),
        0xEA00E339 => ("TpAblMemoryHealRead", "Memory Heal BIST Read"),
        0xEA00E33A => ("TpAblMemoryHealRepair", "Memory Heal BIST Repair"),
        0xEA00E33B => (
            "TpAblTimeoutAtSwitchToMemoryTrainingState",
            "Timeout at PMFW SwitchToMemoryTrainingState",
        ),
        0xEA00E33D => {
            ("TpAblMemoryDdrTrainingComplete", "DDR PMU training complete")
        }
        0xEA00E33E => (
            "TpAblTimeoutAtSwitchToStartupDfPstate",
            "Timeout at PMFW SwitchToStartupDfPstate",
        ),
        0xEA00E340 => ("TpAblMemoryDdrTrainingStart", "DDR PMU training start"),
        0xEA00E341 => (
            "TpAblMemoryDdrTrainingPsateStart",
            "DDR PMU training for P-State Start",
        ),
        0xEA00E342 => (
            "TpAblMemoryDdrTrainingPsateEnd",
            "DDR PMU training for P-State End",
        ),
        0xEA00E343 => (
            "TpAblMemoryDdrSpdVerifyCrcFailure",
            "DDR DIMM SPD verify CRC failure",
        ),
        0xEA00E344 => (
            "TpAblMemoryDdrSpdInvalidFieldValue",
            "DDR DIMM SPD Invalid Field Value",
        ),
        0xEA00E350 => (
            "TpAblMemoryDdrRuntimePostPackageRepairBegin",
            "DDR Runtime Post Package Repair Begin",
        ),
        0xEA00E351 => (
            "TpAblMemoryDdrRuntimePostPackageRepairEnd",
            "DDR Runtime Post Package Repair End",
        ),
        0xEA00E352 => ("TpAblMemMORStart", "MOR Start"),
        0xEA00E353 => ("TpAblMemMOREnd", "MOR End"),
        0xEA00E354 => ("TpAblMemMORExecuted", "MOR Executed"),
        0xEA00EFFF => ("EndAgesaTps", "EndAgesas"),

        // ABL1 Codes
        0xEA00E0B0 => ("TpAbl1Begin", "ABL 1 Begin"),
        0xEA00E0B1 => ("TpAbl1Initialization", "ABL 1 Initialization"),
        0xEA00E0B2 => ("TpAbl1DfEarly", "ABL 1 DF Early"),
        0xEA00E0B3 => ("TpAbl1DfPreTraining", "ABL 1 DF Pre Training"),
        0xEA00E0B4 => ("TpAbl1DebugSync", "ABL 1 Debug Synchronization"),
        0xEA00E0B5 => ("TpAbl1ErrorDetected", "ABL 1 Error Detected"),
        0xEA00E0B6 => (
            "TpAbl1GlobalMemErrorDetected",
            "ABL 1 Global memory error detected",
        ),
        0xEA00E0B7 => ("TpAbl1End", "ABL 1 End"),
        0xEA00E0D4 => ("TpAbl1EnterMemFlow", "ABL 1 Enter Memory Flow"),
        0xEA00E0D5 => (
            "TpAbl1MemFlowMemClkSync",
            "Memory flow memory clock synchronization",
        ),
        0xEA00E107 => ("TpAbl1bDebugSync", "ABL 1b Debug Synchronization"),
        0xEA00E109 => ("TpAbl1bBegin", "ABL 1b Begin"),
        0xEA00E10C => ("TpAbl18End", "ABL 18 End"),
        0xEA00E10D => ("TpAbl18ResumeInitialization", "ABL 18 Resume boot"),
        0xEA00E10E => ("TpAbl15End", "ABL 15 End"),
        0xEA00E10F => ("TpAbl15Initialization", "ABL 15 Initialization"),

        // ABL2 Codes
        0xEA00E0B8 => ("TpAbl2Begin", "ABL 2 Begin"),
        0xEA00E0B9 => ("TpAbl2Initialization", "ABL 2 Initialization"),
        0xEA00E0BA => ("TpAbl2DfAfterTraining", "ABL 2 After Training"),
        0xEA00E0BB => ("TpAbl2DebugSync", "ABL 2 Debug Synchronization"),
        0xEA00E0BC => ("TpAbl2ErrorDetected", "ABL 2 Error detected"),
        0xEA00E0BD => (
            "TpAbl2GlobalMemErrorDetected",
            "ABL 2 Global memory error detected",
        ),
        0xEA00E0BE => ("TpAbl2End", "ABL 2 End"),

        // ABL3 Codes
        0xEA00E0BF => ("TpAbl3Begin", "ABL 3 Begin"),
        0xEA00E0C0 => ("TpAbl3Initialization", "ABL 3 Initialization"),
        0xEA00E1C0 => ("TpAbl3GmiGopInitStage1", "ABL 3 GMI/xGMI Init Stage 1"),
        0xEA00B1C0 => (
            "TpAbl3GmiGopInitStage1Warning",
            "ABL 3 GMI/xGMI Init Stage 1 Warning",
        ),
        0xEA00F1C0 => {
            ("TpAbl3GmiGopInitState1Error", "ABL 3 GMI/xGMI Init Stage 1 Error")
        }
        0xEA00E2C0 => ("TpAbl3GmiGopInitStage2", "ABL 3 GMI/xGMI Init Stage 2"),
        0xEA00B2C0 => (
            "TpAbl3GmiGopInitStage2Warning",
            "ABL 3 GMI/xGMI Init Stage 2 Warning",
        ),
        0xEA00F2C0 => {
            ("TpAbl3GmiGopInitState2Error", "ABL 3 GMI/xGMI Init Stage 2 Error")
        }
        0xEA00E3C0 => ("TpAbl3GmiGopInitStage3", "ABL 3 GMI/xGMI Init Stage 3"),
        0xEA00B3C0 => (
            "TpAbl3GmiGopInitStage3Warning",
            "ABL 3 GMI/xGMI Init Stage 3 Warning",
        ),
        0xEA00F3C0 => {
            ("TpAbl3GmiGopInitState3Error", "ABL 3 GMI/xGMI Init Stage 3 Error")
        }
        0xEA00E4C0 => ("TpAbl3GmiGopInitStage4", "ABL 3 GMI/xGMI Init Stage 4"),
        0xEA00B4C0 => (
            "TpAbl3GmiGopInitStage4Warning",
            "ABL 3 GMI/xGMI Init Stage 4 Warning",
        ),
        0xEA00F4C0 => {
            ("TpAbl3GmiGopInitState4Error", "ABL 3 GMI/xGMI Init Stage 4 Error")
        }
        0xEA00E5C0 => ("TpAbl3GmiGopInitStage5", "ABL 3 GMI/xGMI Init Stage 5"),
        0xEA00B5C0 => (
            "TpAbl3GmiGopInitStage5Warning",
            "ABL 3 GMI/xGMI Init Stage 5 Warning",
        ),
        0xEA00F5C0 => {
            ("TpAbl3GmiGopInitState5Error", "ABL 3 GMI/xGMI Init Stage 5 Error")
        }
        0xEA00E6C0 => ("TpAbl3GmiGopInitStage6", "ABL 3 GMI/xGMI Init Stage 6"),
        0xEA00B6C0 => (
            "TpAbl3GmiGopInitStage6Warning",
            "ABL 3 GMI/xGMI Init Stage 6 Warning",
        ),
        0xEA00F6C0 => {
            ("TpAbl3GmiGopInitState6Error", "ABL 3 GMI/xGMI Init Stage 6 Error")
        }
        0xEA00E7C0 => ("TpAbl3GmiGopInitStage7", "ABL 3 GMI/xGMI Init Stage 7"),
        0xEA00E8C0 => ("TpAbl3GmiGopInitStage8", "ABL 3 GMI/xGMI Init Stage 8"),
        0xEA00E9C0 => ("TpAbl3GmiGopInitStage9", "ABL 3 GMI/xGMI Init Stage 9"),
        0xEA00F9C0 => {
            ("TpAbl3GmiGopInitStage9Error", "ABL 3 GMI/xGMI Init Stage 9 Error")
        }
        0xEA00EAC0 => {
            ("TpAbl3GmiGopInitStage10", "ABL 3 GMI/xGMI Init Stage 10")
        }
        0xEA00FAC0 => (
            "TpAbl3GmiGopInitStage10Error",
            "ABL 3 GMI/xGMI Init Stage 10 Error",
        ),
        0xEA00E0C1 => ("TpAbl3ProgramUmcKeys", "ABL 3 Program UMC Keys"),
        0xEA00E0C2 => {
            ("TpAbl3DfFinalInitialization", "ABL 3 DF Final Initialization")
        }
        0xEA00E0C3 => {
            ("TpAbl3ExecuteSyncFunction", "ABL 3 Execute Sync Function")
        }
        0xEA00E0C4 => ("TpAbl3DebugSync", "ABL 3 Debug Synchronization"),
        0xEA00E0C5 => ("TpAbl3ErrorDetected", "ABL 3 Error Detected"),
        0xEA00E0C6 => (
            "TpAbl3GlobalMemErrorDetected",
            "ABL 3 Global memory error detected",
        ),
        0xEA00E0D3 => ("TpAbl3End", "ABL 3 End"),

        // ABL4 Codes
        0xEA00E0C7 => ("TpAbl4ColdInitialization", "ABL 4 Init - cold boot"),
        0xEA00E0C8 => ("TpAbl4MemTest", "ABL 4 Memory test - cold boot"),
        0xEA00E0C9 => ("TpAbl4Apob", "ABL 4 APOB Init - cold boot"),
        0xEA00E0CA => {
            ("TpAbl4Finalize", "ABL 4 Finalize memory settings - cold boot")
        }
        0xEA00E0CB => (
            "TpAbl4CpuInizialOptimizedBoot",
            "ABL 4 CPU Init Optimized Boot - cold boot",
        ),
        0xEA00E0CC => {
            ("TpAbl4GmicieTraining", "ABL 4 GMI/PCIe Training - cold boot")
        }
        0xEA00E0CD => ("TpAbl4ColdEnd", "ABL 4 Cold boot End"),
        0xEA00E0CE => {
            ("TpAbl4ResumeInitialization", "ABL 4 Init - Resume boot")
        }
        0xEA00E0CF => ("TpAbl4ResumeEnd", "ABL 4 Resume End"),
        0xEA00E0D0 => ("TpAbl4End", "ABL 4 End Cold/Resume boot"),
        0xEA00E108 => ("TpAbl4bDebugSync", "ABL 4b Debug Synchronization"),
        0xEA00E10A => ("TpAbl4bBegin", "ABL 4b Begin"),

        // IDS Interface Callouts
        0xEA00E0E0 => {
            ("TpIfBeforeGetIdsData", "Before IDS callout to get IDS data")
        }
        0xEA00E0E1 => {
            ("TpIfAfterGetIdsData", "After IDS callout to get IDS data")
        }

        // ABL6 Codes
        0xEA00E102 => ("TpAbl6End", "ABL 6 End"),
        0xEA00E103 => ("TpAbl6Initialization", "ABL 6 Initialization"),
        0xEA00E106 => (
            "TpAbl6GlobalMemErrorDetected",
            "ABL 6 Global memory error detected",
        ),

        // ABL7 Codes
        0xEA00E0E2 => ("TpAbl7DebugSync", "ABL 7 Debug Synchronization"),
        0xEA00E100 => ("TpAbl7End", "ABL 7 End"),
        0xEA00E101 => ("TpAbl7ResumeInitialization", "ABL 7 Resume boot"),

        // APOB & CPU Misc
        0xEA00E10B => {
            ("TpProcApobHmacFailOnS3", "BSP HMAC fail on APOB Header")
        }
        0xEA00E110 => {
            ("TpProcBeforeUmcBasedDeviceInit", "Before UMC based device init")
        }
        0xEA00E111 => {
            ("TpProcAfterUmcBasedDeviceInit", "After UMC based device init")
        }
        0xEA00E112 => ("TpProcCcxDowncoreEntry", "CCX Downcore Entry"),
        0xEA00E113 => ("TpProcCcxDowncoreExit", "CCX Downcore Exit"),

        // Error & Event Codes
        0xEA00E2A1 => ("TpAblErrorUnknown", "Unknown Error"),
        0xEA00E2A3 => ("TpAblErrorLogInitError", "Error Log Init Error"),
        0xEA00E2A4 => {
            ("TpAblErrorOdtHeap", "On DIMM Thermal Heap allocation error")
        }
        0xEA00E2A5 => ("TpAblErrorMemoryTest", "Memory test error"),
        0xEA00E2A6 => {
            ("TpAblErrorExecutingMemoryTest", "Error executing memory test")
        }
        0xEA00E2A7 => (
            "TpAblErrorDpprMemAutoHeapAlocError",
            "DDR Post Package Repair Heap Alloc error",
        ),
        0xEA00E2A8 => (
            "TpAblErrorDpprNoApobHeapAlocError",
            "DDR Post Package Repair APOB Heap Alloc error",
        ),
        0xEA00E2A9 => (
            "TpAblErrorDpprNoPprTblHeapAlocError",
            "DDR Post Package Repair PPR Table Heap Alloc error",
        ),
        0xEA00E2AA => {
            ("TpAblErrorEccMemAutoHeapAlocError", "ECC Mem Auto Alloc error")
        }
        0xEA00E2AB => {
            ("TpAblErrorSocScanHeapAlocError", "SoC Scan Heap Alloc error")
        }
        0xEA00E2AC => ("TpAblErrorSocScanNoDieError", "SoC Scan No Die error"),
        0xEA00E2AD => {
            ("TpAblErrorNbTecHeapAlocError", "NB Tech Heap Alloc error")
        }
        0xEA00E2AE => ("TpAblErrorNoNbConstError", "No NB Constructor error"),
        0xEA00E2B0 => {
            ("TpAblErrorNoTechConstError", "No Tech Constructor error")
        }
        0xEA00E2B3 => {
            ("TpAblErrorAbl2NoNbConst", "ABL2 No NB Constructor error")
        }
        0xEA00E2B4 => ("TpAblErrorAbl3AutoAloc", "ABL3 Auto Allocation error"),
        0xEA00E2B5 => {
            ("TpAblErrorAbl3NoNbConst", "ABL3 No NB Constructor error")
        }
        0xEA00E2B7 => ("TpAblErrorAbl2Gen", "ABL2 General error"),
        0xEA00E2B8 => ("TpAblErrorAbl3Gen", "ABL3 General error"),
        0xEA00E2B9 => ("TpAblErrorGetTargetSpeed", "Get Target Speed error"),
        0xEA00E2BA => {
            ("TpAblErrorFlowP1FamilySupport", "Flow P1 Family Support error")
        }
        0xEA00E2BB => {
            ("TpAblErrorNoValidDdr4Dimms", "No Valid DDR4 DIMMs error")
        }
        0xEA00E2BC => ("TpAblErrorNoDimmPresent", "No DIMM Present error"),
        0xEA00E2BD => {
            ("TpAblErrorFlowP2FamilySupport", "Flow P2 Family Support error")
        }
        0xEA00E2BE => (
            "TpAblErrorHeapDealocForPmuSramMsgBlock",
            "Heap Dealloc for PMU SRAM Msg Block error",
        ),
        0xEA00E2BF => ("TpAblErrorDdrRecovery", "DDR Recovery error"),
        0xEA00EBC0 => ("TpAblErrorRrwTest", "RRW Test error"),
        0xEA00E2C1 => ("TpAblErrorOdtInit", "On Die Thermal error"),
        0xEA00E2C2 => (
            "TpAblErrorHeapAllocForDctStructAndChDefStruct",
            "Heap Alloc for DCT/ChDef Struct error",
        ),
        0xEA00E2C3 => (
            "TpAblErrorHeapAlocForPmuSramMsgBlock",
            "Heap Alloc for PMU SRAM Msg Block error",
        ),
        0xEA00E2C4 => {
            ("TpAblErrorHeapPhyPllLockFailure", "Phy PLL Lock Failure")
        }
        0xEA00E2C5 => ("TpAblErrorPmuTraining", "PMU Training error"),
        0xEA00E2C6 => (
            "TpAblErrorFailureToLoadOrVerifyPmuFw",
            "Failure to Load/Verify PMU FW",
        ),
        0xEA00E2C7 => (
            "TpAblErrorAllocateForPmuSramMsgBlockNoInit",
            "Allocate PMU SRAM Msg Block No Init error",
        ),
        0xEA00E2C8 => (
            "TpAblErrorFailureBiosPmuFwMismatchAgesaPmuFwVersion",
            "BIOS PMU FW / AGESA PMU FW version mismatch",
        ),
        0xEA00E2C9 => ("TpAblErrorAgesaMemoryTest", "AGESA memory test error"),
        0xEA00E2CA => (
            "TpAblErrorDeallocateForPmuSramMsgBlock",
            "Dealloc PMU SRAM Msg Block error",
        ),
        0xEA00E2CB => {
            ("TpAblErrorModuleTypeMismatchRDimm", "Module Type Mismatch RDIMM")
        }
        0xEA00E2CC => (
            "TpAblErrorModuleTypeMismatchLRDimm",
            "Module Type Mismatch LRDIMM",
        ),
        0xEA00E2CD => ("TpAblErrorMemAutoNvdimm", "Mem Auto NVDIMM error"),
        0xEA00E2CE => ("TpAblErrorUnknownResponse", "Unknown Response error"),
        0xEA00E2D0 => (
            "TpAblErrorOverClockErrorPmuTraining",
            "Overclock PMU Training error",
        ),
        0xEA00E2D1 => ("TpAblErrorAbl1GenError", "ABL1 General Error"),
        0xEA00E2D2 => ("TpAblErrorAbl2GenError", "ABL2 General Error"),
        0xEA00E2D3 => ("TpAblErrorAbl3GenError", "ABL3 General Error"),
        0xEA00E2D4 => ("TpAblErrorAbl5GenError", "ABL5 General Error"),
        0xEA00E2D5 => {
            ("TpAblErrorOverClockMemInit", "Overclock Mem Init Error")
        }
        0xEA00E2D6 => {
            ("TpAblErrorOverClockMemOther", "Overclock Mem Other Error")
        }
        0xEA00E2D7 => ("TpAblErrorAbl6GenError", "ABL6 General Error"),
        0xEA00E2D8 => ("TpEventLogInit", "Event Log Error"),
        0xEA00E2D9 => ("TpAblErrorAbl1FatalError", "FATAL ABL1 Error"),
        0xEA00E2DA => ("TpAblErrorAbl2FatalError", "FATAL ABL2 Error"),
        0xEA00E2DB => ("TpAblErrorAbl3FatalError", "FATAL ABL3 Error"),
        0xEA00E2DC => ("TpAblErrorAbl4FatalError", "FATAL ABL4 Error"),
        0xEA00E2DD => (
            "TpAblErrorSlaveSyncFunctionExecutionError",
            "Slave Sync function execution Error",
        ),
        0xEA00E2DE => (
            "TpAblErrorSlaveSyncCommWithDataSentToMasterError",
            "Slave Sync comm data sent to master Error",
        ),
        0xEA00E2DF => (
            "TpAblErrorSlaveBroadcastCommFromMasterToSlaveError",
            "Slave broadcast comm master->slave Error",
        ),
        0xEA00E2E0 => ("TpAblErrorAbl6FatalError", "FATAL ABL6 Error"),
        0xEA00E2E1 => ("TpAblErrorSlaveOfflineMsgError", "Slave Offline Error"),
        0xEA00E2E2 => (
            "TpAblErrorSlaveInformsMasterErrorInoError",
            "Slave Informs Master Error Info Error",
        ),
        0xEA00E2E3 => (
            "TpAblErrorHeapLocateForPmuSramMsgBlock",
            "Heap Locate for PMU SRAM Msg Block Error",
        ),
        0xEA00E2E4 => ("TpAblErrorAbl2AutoAloc", "ABL2 Auto Alloc Error"),
        0xEA00E2E5 => (
            "TpAblErrorFlowP3FamilySupport/TpAblErrorAbl4GenError",
            "Flow P3 Family Support / ABL 4 General Error",
        ),
        0xEA00E2E7 => (
            "TpAblErrorMixRdimmLrdimmInChannel",
            "Mix RDIMM & LRDIMM in a channel",
        ),
        0xEA00E2E8 => (
            "TpAblErrorMemoryPresentOnDisconnected",
            "Memory Present on Disconnected Channel",
        ),
        0xEA00E2EB => {
            ("TpAblErrorMbistHeapAlloc", "MBIST Heap Allocation Error")
        }
        0xEA00E2EC => ("TpAblErrorMbistResultsError", "MBIST Results Error"),
        0xEA00E2ED => {
            ("TpAblErrorNoDimmSmbusInfoError", "No DIMM SMBus Info Error")
        }
        0xEA00E2EE => {
            ("TpAblErrorPorMaxFreqTblError", "POR Max Freq Table Error")
        }
        0xEA00E2EF => (
            "TpAblErrorUnsupportedDimmConfuglError",
            "Unsupported DIMM Config Error",
        ),
        0xEA00E2F0 => ("TpAblErrorNoPsTableError", "No Ps Table Error"),
        0xEA00E2F1 => (
            "TpAblErrorCadBusTmgNoFoundError",
            "CAD Bus Timing Not Found Error",
        ),
        0xEA00E2F2 => (
            "TpAblErrorDataBusTmgNoFoundError",
            "Data Bus Timing Not Found Error",
        ),
        0xEA00E2F3 => {
            ("TpAblErrorLrIbtNotFoundError", "LRDIMM IBT Not Found Error")
        }
        0xEA00E2F4 => (
            "TpAblErrorUnsupportedDimmConfigMaxFreqError",
            "Unsupported DIMM Config Max Freq Error",
        ),
        0xEA00E2F5 => ("TpAblErrorMr0NotFoundError", "MR0 Not Found Error"),
        0xEA00E2F6 => {
            ("TpAblErrorOdtPAtNotFoundError", "ODT Pattern Not Found Error")
        }
        0xEA00E2F7 => (
            "TpAblErrorRc10OpSpeedNotFoundError",
            "RC10 Op Speed Not Found Error",
        ),
        0xEA00E2F8 => {
            ("TpAblErrorRc2IbtNotFoundError", "RC2 IBT Not Found Error")
        }
        0xEA00E2F9 => ("TpAblErrorRttNotFoundError", "RTT Not Found Error"),
        0xEA00E2FA => {
            ("TpAblErrorChecksumReStrtError", "Checksum ReStrt Error")
        }
        0xEA00E2FB => ("TpAblErrorNoChipselectError", "No Chipselect Error"),
        0xEA00E2FC => {
            ("TpAblErrorNoCommonCasLAtError", "No Common CAS Latency Error")
        }
        0xEA00E2FD => (
            "TpAblErrorCasLatXceedsTaaMaxError",
            "CAS Latency exceeds Taa Max Error",
        ),
        0xEA00E2FE => (
            "TpAblErrorNvdimmArmMissmatcPowerPolicyError",
            "NVDIMM Arm Mismatch Power Policy Error",
        ),
        0xEA00E2FF => (
            "TpAblErrorNvdimmArmMissmatchPowerSouceError",
            "NVDIMM Arm Mismatch Power Source Error",
        ),
        0xEA00E300 => ("TpAblErrorAbl1MemInitError", "ABL 1 Mem Init Error"),
        0xEA00E301 => ("TpAblErrorAbl2MemInitError", "ABL 2 Mem Init Error"),
        0xEA00E302 => ("TpAblErrorAbl4MemInitError", "ABL 4 Mem Init Error"),
        0xEA00E303 => ("TpAblErrorAbl6MemInitError", "ABL 6 Mem Init Error"),
        0xEA00E304 => {
            ("TpAblErrorAbl1ErrorReportError", "ABL 1 Error Report Error")
        }
        0xEA00E305 => {
            ("TpAblErrorAbl2ErrorReportError", "ABL 2 Error Report Error")
        }
        0xEA00E306 => {
            ("TpAblErrorAbl3ErrorReportError", "ABL 3 Error Report Error")
        }
        0xEA00E307 => {
            ("TpAblErrorAbl4ErrorReportError", "ABL 4 Error Report Error")
        }
        0xEA00E308 => {
            ("TpAblErrorAbl6ErrorReportError", "ABL 6 Error Report Error")
        }
        0xEA00E309 => {
            ("TpAblErrorAbl7ErrorReportError", "ABL 7 Error Report Error")
        }
        0xEA00E30A => (
            "TpAblErrorMsgSlaveSyncFunctionExecutionError",
            "Slave Sync Function Execution Error",
        ),
        0xEA00E30B => ("TpAblErrorSlaveOfflineError", "Slave Offline Error"),
        0xEA00E30C => ("TpAblErrorSyncMasterError", "Sync Master Error"),
        0xEA00E30D => (
            "TpAblErrorSlaveInformsMasterInfoMsgError",
            "Slave Informs Master Info Msg Error",
        ),
        0xEA00E30E => {
            ("TpAblErrorMemLrdimmMixCfgError", "Mix vendor LRDIMM in channel")
        }
        0xEA00E30F => ("TpAblErrorGenAssertError", "General Assert Error"),
        0xEA00E310 => (
            "TpAblErrorNoDimmOnAnyChannelInSystem",
            "No DIMMs on any channel in system",
        ),
        0xEA00E311 => {
            ("TpAblErrorSharedHeapAlocError", "Shared Heap Alloc error")
        }
        0xEA00E312 => ("TpAblErrorMainHeapAlocError", "Main Heap Alloc error"),
        0xEA00E313 => {
            ("TpAblErrorSharedAutolocError", "Shared Heap Locate error")
        }
        0xEA00E314 => ("TpAblErrorMainAutolocError", "Main Heap Locate error"),
        0xEA00E316 => (
            "TpAblErrorNoMemoryAvailableInSystem",
            "No memory available in system",
        ),
        0xEA00E320 => (
            "TpAblErrorMixedEccAndNonEccDimmInChannel",
            "Mixed ECC and Non-ECC DIMM in channel",
        ),
        0xEA00E321 => (
            "TpAblErrorMixed3DSAndNon3DSDimmInChannel",
            "Mixed 3DS and Non-3DS DIMM in channel",
        ),
        0xEA00E322 => (
            "TpAblErrorMixedX4AndX8DimmInChannel",
            "Mixed x4 and x8 DIMM in channel",
        ),
        0xEA00E327 => (
            "TpAblErrorS0i3DfRestoreBufferError",
            "S0i3 DF restore buffer Error",
        ),
        0xEA00E328 => (
            "TpAblErrorCpuOPNMismatchInSockets",
            "CPU OPN Mismatch in Multi Socket",
        ),
        0xEA00E329 => (
            "TpProcRecoverableApcbChecksumError",
            "Recoverable APCB Checksum Error",
        ),
        0xEA00E32A => {
            ("TpProcFatalApcbChecksumError", "Fatal APCB Checksum Error")
        }
        0xEA00E32B => ("TpAblErrorBistFailure", "BIST Failure"),
        0xEA00E32C => {
            ("TpAblErrorDdrTypeMismatchDdr5", "DDR Type Mismatch DDR5")
        }
        0xEA00E32D => (
            "TpAblErrorMixDifferentEccSizeDimmInChannel",
            "Mix DIMM with different ECC bit size in channel",
        ),
        0xEA00E32E => (
            "TpAblErrorCantRecoverI2cBus",
            "Cannot recover I2C bus (needs power cycle)",
        ),
        0xEA00E32F => ("TpAblErrorI2cResetFailure", "I2C reset failure"),
        0xEA00E330 => {
            ("TpAblErrorModuleTypeMismatch", "DDR Module Type Mismatch")
        }
        0xEA00E331 => ("TpAblErrorDimmPmicError", "PMIC Error"),
        0xEA00E332 => ("TpAblErrorIncompatibleOPN", "Incompatible OPN"),
        0xEA00E333 => (
            "TpAblErrorCantRecoverI3cBus",
            "Cannot recover I3C bus (needs power cycle)",
        ),
        0xEA00E334 => ("TpAblErrorI3cResetFailure", "I3C reset failure"),
        0xEA00E335 => (
            "TpAblErrorAbsenceAcPowerOrWlanApcbData",
            "Missing AC-Power/WLAN GPIO APCB Data",
        ),
        0xEA00E33C => (
            "TpAblErrorDimmWithSpecificVendorRcdVersion",
            "DIMM with RCD Montage version B1 detected",
        ),
        0xEA00E33F => (
            "TpAblErrorDimmWithSpecificPMICVendorVersion",
            "DIMM with TI PMIC rev 1.1 (XTPS) detected",
        ),
        0xEA00E345 => (
            "TpAblErrorUnsupportedModTypeCDimm",
            "CDimm/Socdimm module type detected",
        ),
        0xEA00E346 => {
            ("TpAblError3DSDimmInSp6System", "3DS DIMM in SP6 system")
        }
        0xEA00E347 => ("TpAblErrorSelfHealingBist", "Self-Healing BIST Error"),
        0xEA00E360 => ("TpAblErrorAPCBBoardId", "APCB board id check failure"),

        // ABL 1b Special Flow
        0xEA00E2B1 => {
            ("TpAblErrorAbl1bAutoAloc", "ABL1b Auto Allocation error")
        }
        0xEA00E2B2 => {
            ("TpAblErrorAbl1bNoNbConst", "ABL1b No NB Constructor error")
        }
        0xEA00E2B6 => ("TpAblErrorAbl1bGen", "ABL1b General error"),

        // ABL Functions & End Marker
        0xEA00E60B => {
            ("TpAblFunctionsExecutionBefore", "ABL Functions execute Before")
        }
        0xEA00E60C => ("TpAblFunctionsExecutionStart", "ABL Functions execute"),
        0xEA10AD68 => ("TpAblLoadApcb", "ABL Load APCB"),

        _ => return None,
    })
}

fn look_up_apcb_token(uid: u32) -> Option<&'static str> {
    Some(match uid {
        0x00F3_7EE3 => "APCB_TOKEN_UID_TRUNCATE_CXl_MEMORY",
        0x00FF_717D => "APCB_TOKEN_UID_MEM_PMIC_REG_1A",
        0x0141_8FFF => "APCB_TOKEN_UID_MEM_TSOD_CMD_THR_10_DDR",
        0x014D_F1CE => "APCB_TOKEN_UID_MEM_PMIC_PERSISTENT_ERROR_DDR",
        0x014F_BF20 => "APCB_TOKEN_UID_MEMORYLRDIMMCAPABLE",
        0x016D_A8CA => "APCB_TOKEN_UID_PSP_SYSTEM_TPM_CONFIG",
        0x01A9_16BC => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S1_L2",
        0x01B7_B701 => "APCB_TOKEN_UID_CCX_CCD_CTRL",
        0x026B_4760 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L1_P01",
        0x02FC_8CA9 => "APCB_TOKEN_UID_MEM_MBIST_AGGRESSORS_CHNL_DDR",
        0x0339_070D => "APCB_TOKEN_UID_MEM_RTT_NOM_WR_P1_DDR",
        0x03CE_1180 => "APCB_TOKEN_UID_MEMORYMODEUNGANGED",
        0x03DA_06E0 => "APCB_TOKEN_UID_FCH_PWRFAIL_EARLY_SHADOW",
        0x03DD_2258 => {
            "APCB_TOKEN_UID_CCX_L3_XI_PREFETCH_REQ_THROTTLE_LO_THRESH"
        }
        0x03E9_8A84 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRAS_DDR4",
        0x0460_ABE8 => "APCB_TOKEN_UID_PSP_TP_PORT",
        0x04CB_D6B1 => "APCB_TOKEN_UID_UMADISPLAYRESOLUTION",
        0x04E6_A482 => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_ADDR_CMD_PARITY_ERROR_MAX_REPLAY_DDR4"
        }
        0x04F2_0275 => "APCB_TOKEN_UID_MEM_PMIC_REG_21",
        0x05D0_8D49 => "APCB_TOKEN_UID_SECOND_PCIE_LINK_DEVICE",
        0x05EA_C330 => "APCB_TOKEN_UID_MEM_PMIC_REG_32",
        0x0636_BDA8 => "APCB_TOKEN_UID_MEM_SPECIFIC_VENDOR_DIE_CE_WA",
        0x0639_6763 => "APCB_TOKEN_UID_FOURTH_PCIE_LINK_SPEED",
        0x0645_76CA => "APCB_TOKEN_UID_DF_PDR_TUNING",
        0x0645_8213 => "APCB_TOKEN_UID_MEM_TSOD_CMD_THR_0_DDR",
        0x0647_28EF => "APCB_TOKEN_UID_DF_P2P_ORDERED_WRITES",
        0x0677_966C => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER2_T_MODE_DDR4",
        0x06E0_6198 => "APCB_TOKEN_UID_BMC_LEGACY_IO_PORT",
        0x071B_74FD => "APCB_TOKEN_UID_CCD0_BITMAP_DOWN_CORE_CTRL",
        0x0789_210C => "APCB_TOKEN_UID_DIMMTYPEDDDR3CAPABLE",
        0x07A5_DB75 => "APCB_TOKEN_UID_SME_MK_ENABLE",
        0x07C5_7E72 => "APCB_TOKEN_UID_MEM_PROC_ODT_PULL_DOWN_IMP_DDR",
        0x081C_2C0F => "APCB_TOKEN_UID_L3_BIST",
        0x082D_6E55 => "APCB_TOKEN_UID_MEM_TIMING_TWR_DDR",
        0x0853_CDAA => "APCB_TOKEN_UID_MEM_MAXACTIVATECOUNT",
        0x0857_11CF => "APCB_TOKEN_UID_MEM_PPT_CTRL_DDR",
        0x0870_533F => "APCB_TOKEN_UID_FOURTH_PCIE_LINK_START_LANE",
        0x088B_9701 => "APCB_TOKEN_UID_DF_XGMI_PRESET_P11",
        0x08A4_5920 => "APCB_TOKEN_UID_DF_GMI_ENCRYPT",
        0x08E9_9B01 => "APCB_TOKEN_UID_MEM_TIMING_TRDRDDD_DDR",
        0x09B0_0CD0 => "APCB_TOKEN_UID_FOURTH_PCIE_LINK_FUNCTION",
        0x09C5_BCCC => "APCB_TOKEN_UID_CCX_P0_DID",
        0x09D5_2E5F => "APCB_TOKEN_UID_MEM_RTT_NOM_RD_P1_DDR",
        0x0C43_82E8 => "APCB_TOKEN_UID_PROG_SDXI_CLASS_CODE",
        0x0C47_3E1C => "APCB_TOKEN_UID_PSP_EVENT_LOG_DISPLAY",
        0x0D0A_E86F => "APCB_TOKEN_UID_CBS_CMN_MEM_MBIST_EN",
        0x0D46_186D => "APCB_TOKEN_UID_MEM_CTRLLER_PMU_TRAIN_FFE_DDR4",
        0x0DB8_CB47 => "APCB_TOKEN_UID_MEM_TIMING_TRP_DDR",
        0x0DB9_89C4 => "APCB_TOKEN_UID_XGMI_CHANNEL_TYPE",
        0x0DC9_6471 => "APCB_TOKEN_UID_ESPI_MMIORANGE2_SIZE",
        0x0EF0_8D04 => "APCB_TOKEN_UID_CBS_CMN_MEM_ADDRESS_HASH_BANK_DDR4",
        0x0F3A_8F7F => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L2_P23",
        0x0F4C_7789 => "APCB_TOKEN_UID_GNB_ADDI_FEAT_CFG",
        0x1003_0EF7 => "APCB_TOKEN_UID_MEM_PMIC_REG_2C",
        0x1014_364F => "APCB_TOKEN_UID_CBS_CMN_MEM_CAD_BUS_CKE_DRV_STREN_DDR4",
        0x1039_7E9A => "APCB_TOKEN_UID_ESPI_IORANGE1_BASE",
        0x1058_0654 => "APCB_TOKEN_UID_X3DSTACKOVERRIDE",
        0x1084_9D6C => "APCB_TOKEN_UID_FORCEPWRDOWNTHROTEN",
        0x108B_B3E6 => "APCB_TOKEN_UID_MEM_MBIST_PATTERN_LENGTH_DDR",
        0x1097_E009 => "APCB_TOKEN_UID_SECOND_PCIE_LINK_FUNCTION",
        0x10B5_0ABC => "APCB_TOKEN_UID_MEM_TIMING_TWRWRDD_DDR",
        0x10B8_7C7D => "APCB_TOKEN_UID_PSP_SFS_ENABLE",
        0x111C_DE0D => "APCB_TOKEN_UID_FCH_SATA_SVID",
        0x11D0_001E => "APCB_TOKEN_UID_TEST",
        0x1307_3172 => "APCB_TOKEN_UID_CCD8_BITMAP_DOWN_CORE_CTRL",
        0x1333_32DF => "APCB_TOKEN_UID_MEM_URGREFLIMIT",
        0x1382_572D => "APCB_TOKEN_UID_MEM_TIMING_TRDWR_DDR",
        0x1391_93BC => "APCB_TOKEN_UID_MEM_RAAIMT_DDR",
        0x143F_3963 => "APCB_TOKEN_UID_BMC_END_LANE",
        0x1449_3D4B => "APCB_TOKEN_UID_MEM_TSOD_TT_START_TEMP_DDR",
        0x1475_6DDD => "APCB_TOKEN_UID_MEM_AES",
        0x1564_1EA0 => "APCB_TOKEN_UID_MEM_PMU_TRAINING_RETRY_COUNT",
        0x1608_3880 => "APCB_TOKEN_UID_AOD_CCD9_CORE_CTRL",
        0x1773_FBE3 => "APCB_TOKEN_UID_ESPI_DATA_SEL_GPIO",
        0x17E5_9442 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L2_P23",
        0x17EE_3EDE => "APCB_TOKEN_UID_MEM_PMIC_REG_2A",
        0x1903_05DF => "APCB_TOKEN_UID_AUTOREFFINEGRANMODE",
        0x191E_F7A1 => "APCB_TOKEN_UID_AOD_CCD12_CORE_CTRL",
        0x1A46_95E8 => "APCB_TOKEN_UID_CCD10_BITMAP_DOWN_CORE_CTRL",
        0x1A56_CBF4 => "APCB_TOKEN_UID_MEM_PMIC_OPERATION_MODE_DDR",
        0x1A82_F1F6 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRCPAGE_DDR4",
        0x1AB0_02CD => "APCB_TOKEN_UID_CBS_DBG_MEM_RX_DAT_CHN_DLY_DDR4",
        0x1B43_C61C => "APCB_TOKEN_UID_MEM_ADAPTIVE_REFRESH_MANAGEMENT_DDR",
        0x1CCC_9834 => "APCB_TOKEN_UID_IOMMU",
        0x1D0A_4CB8 => "APCB_TOKEN_UID_DF_DBGU_DRAM_TRACE",
        0x1DA2_3853 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_10",
        0x1DE4_DD61 => "APCB_TOKEN_UID_BMC_FUNCTION",
        0x1E97_4F51 => "APCB_TOKEN_UID_CBS_CMN_MEM_ADDR_CMD_SETUP_DDR4",
        0x1EBE_755A => "APCB_TOKEN_UID_CBS_CMN_MEM_PWRDOWNDLY",
        0x1ED8_FAE5 => "APCB_TOKEN_UID_FCH_I3C_TRANSFER_SPEED",
        0x1FB3_5295 => "APCB_TOKEN_UID_UMAMODE",
        0x2003_5400 => "APCB_TOKEN_UID_THIRD_PCIE_LINK_FUNCTION",
        0x2066_7C30 => "APCB_TOKEN_UID_DXIO_PHY_PARAM_DC",
        0x20FF_9FD8 => "APCB_TOKEN_UID_FCH_I2C1_SDA_TX_HOLD",
        0x2158_EFCA => "APCB_TOKEN_UID_I2C_I3C_SMBUS_4",
        0x21AA_0C13 => "APCB_TOKEN_UID_DF_XGMI_PRESET_CONTROL",
        0x2205_08E7 => "APCB_TOKEN_UID_MEM_TSOD_TT_HYSTERESIS_DDR",
        0x2251_A8AA => "APCB_TOKEN_UID_AOD_CCD8_CORE_CTRL",
        0x2266_C144 => "APCB_TOKEN_UID_SCRUBL2RATE",
        0x229E_DFE4 => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_BANK_GROUP_SWAP_DDR4"
        }
        0x22F4_299F => "APCB_TOKEN_UID_WORKLOAD_PROFILE",
        0x2329_5D81 => "APCB_TOKEN_UID_FCH_SPD_CONTROL_OWNERSHIP",
        0x236E_17A6 => "APCB_TOKEN_UID_DF_CXL_STRGLY_ORD_WR",
        0x236E_FFF3 => "APCB_TOKEN_UID_MEM_ECS_COUNT_MODE_DDR",
        0x2389_998F => "APCB_TOKEN_UID_AOD_CCD10_CORE_CTRL",
        0x23B0_B6A1 => "APCB_TOKEN_UID_MEM_MBIST_WORST_CASE_GRAN",
        0x23DD_2705 => "APCB_TOKEN_UID_POWERDOWNMODE",
        0x23F4_6963 => "APCB_TOKEN_UID_CCD2_BITMAP_DOWN_CORE_CTRL",
        0x2447_3329 => "APCB_TOKEN_UID_FCH_SMBUS_SPEED",
        0x249E_08D5 => "APCB_TOKEN_UID_DF_SYS_STORAGE_AT_TOP_OF_MEM",
        0x24B4_5ECD => "APCB_TOKEN_UID_OPN_PLT_COMPAT_FUSING",
        0x257C_2153 => "APCB_TOKEN_UID_CCD3_BITMAP_DOWN_CORE_CTRL",
        0x25FB_6EA6 => "APCB_TOKEN_UID_CBS_CMN_MEM_WRITE_CRC_RETRY_DDR4",
        0x2606_C42E => "APCB_TOKEN_UID_DF_MEM_INTERLEAVING_SIZE",
        0x264B_7625 => "APCB_TOKEN_UID_CBS_CMN_MEM_CAD_BUS_TIMING_CTL_DDR4",
        0x2662_E79D => "APCB_TOKEN_UID_FCH_PWRFAIL_OPTION",
        0x267E_3FB0 => {
            "APCB_TOKEN_UID_FCH_CONSOLE_OUT_SERIAL_PORT_IO_CUSTOMIZED"
        }
        0x2712_CD64 => "APCB_TOKEN_UID_ESPI_MMIORANGE1_SIZE",
        0x2753_0C2F => "APCB_TOKEN_UID_DF_XGMI_PRESET_P13",
        0x275A_3185 => "APCB_TOKEN_UID_MEM_TIMING_TWRWRSC_DDR",
        0x2762_E77B => "APCB_TOKEN_UID_XTRIG7_WORKAROUND",
        0x2784_C3AB => "APCB_TOKEN_UID_MEM_POWER_DOWN_ENTRY_DLY",
        0x27CC_2068 => "APCB_TOKEN_UID_MEM_ADDRESS_HASH_BANK_DDR",
        0x286D_0075 => "APCB_TOKEN_UID_MEM_NVDIMM_POWER_SOURCE",
        0x28B2_71A1 => "APCB_TOKEN_UID_ESPI_MMIORANGE0_SIZE",
        0x29AD_741F => "APCB_TOKEN_UID_MEM_RTT_WR_DDR",
        0x29AD_C904 => "APCB_TOKEN_UID_MEM_MAX_READ_CRC_ERROR_REPLAY",
        0x29F4_9AF8 => "APCB_TOKEN_UID_ESPI_MMIORANGE0_BASE",
        0x2BC2_CA69 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRCPAGE_CTRL_DDR4",
        0x2BF8_781F => "APCB_TOKEN_UID_MEM_DRAM_PDA_ENUM_ID_PROG_MODE_DDR",
        0x2C5A_76B2 => "APCB_TOKEN_UID_MEM_TIMING_TRFC2_DDR",
        0x2C73_3C17 => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S0_L2",
        0x2C81_A37F => "APCB_TOKEN_UID_BMC_LEGACY_IO_BAR_REPLACE",
        0x2CE1_24DC => "APCB_TOKEN_UID_MEM_POPULATION_MSG_CTRL",
        0x2CF3_DAC9 => "APCB_TOKEN_UID_DF_DRAM_NPS",
        0x2CF9_F74D => "APCB_TOKEN_UID_FCH_SATA_6_ENABLE",
        0x2D3B_B9D8 => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_PWR_DN_EN_DDR4",
        0x2E19_9CAA => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRDRD_SC_DDR4",
        0x2FAD_02D2 => "APCB_TOKEN_UID_BDAT_SUPPORT",
        0x2FCD_70C9 => "APCB_TOKEN_UID_PSP_PSB_AUTO_FUSE",
        0x302D_5C04 => "APCB_TOKEN_UID_ECCSYMBOLSIZE",
        0x3096_B9A5 => "APCB_TOKEN_UID_MEM_MAX_UECC_ERROR_REPLAY",
        0x318F_F740 => "APCB_TOKEN_UID_MEM_PMIC_REG_25",
        0x3193_1680 => "APCB_TOKEN_UID_EARLY_CXL_TRAINING",
        0x31A6_AFAD => "APCB_TOKEN_UID_GNB_ADDI_FEAT_DSM",
        0x31F2_DEEF => "APCB_TOKEN_UID_BELOW_4GB_AREA_SIZE",
        0x325A_EF95 => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_DRAM_ECC_SYMBOL_SIZE_DDR4"
        }
        0x32BD_7F95 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_1",
        0x32C1_E7BD => "APCB_TOKEN_UID_ODTS_CMD_THROTTLE_THRESHOLD_DDR",
        0x32EB_3B5B => "APCB_TOKEN_UID_MEM_TIMING_TRFCSB_DDR",
        0x3308_F8E4 => "APCB_TOKEN_UID_ESPI_IORANGE1_SIZE",
        0x3478_7D41 => "APCB_TOKEN_UID_MEM_RESTORE_RTC_DEFAULT_DATE",
        0x3497_0A3C => "APCB_TOKEN_UID_MEMORYBUSFREQUENCYLIMIT",
        0x34DB_C7AF => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L3_P23",
        0x3595_97F5 => "APCB_TOKEN_UID_GNB_SMU_LN2_MODE",
        0x35AA_5977 => "APCB_TOKEN_UID_GNB_MPDMA_TF_ENABLE",
        0x35D6_A4F8 => "APCB_TOKEN_UID_MEM_MBIST_READ_DATA_EYE_VOLTAGE_STEP",
        0x35EE_96F3 => "APCB_TOKEN_UID_DF_REMAP_AT_1TB",
        0x3664_DBA5 => "APCB_TOKEN_UID_MEM_ADDRESS_HASH_SUBCHANNEL_DDR",
        0x36A4_BB5B => "APCB_TOKEN_UID_MEM_CTRLLER_PMU_TRAIN_DFE_DDR4",
        0x37B1_F8CF => "APCB_TOKEN_UID_UMASIZE",
        0x37D1_3B99 => "APCB_TOKEN_UID_CBS_CMN_MEM_CKE_SETUP_DDR4",
        0x391E_6398 => "APCB_TOKEN_UID_FOURTH_PCIE_LINK_DEVICE",
        0x3AF6_7B17 => "APCB_TOKEN_UID_MEM_PARTIAL_RETRANSMIT_DDR",
        0x3B11_F9C6 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_9",
        0x3B1B_99E9 => "APCB_TOKEN_UID_CBS_CMN_MEM_CS_ODT_SETUP_DDR4",
        0x3B6F_BB77 => "APCB_TOKEN_UID_FCH_USB_3_ENABLE",
        0x3B78_2D55 => "APCB_TOKEN_UID_MEM_MBIST_PER_BIT_SLAVE_DIE_REPORT_DDR",
        0x3BF3_23FD => "APCB_TOKEN_UID_SECOND_PCIE_LINK_END_LANE",
        0x3CAA_A3FA => "APCB_TOKEN_UID_DQSTRAININGCONTROL",
        0x3CB8_CBD2 => "APCB_TOKEN_UID_ENABLEPARITY",
        0x3CE4_41F8 => "APCB_TOKEN_UID_AOD_CCD5_CORE_CTRL",
        0x3CF8_A8EC => "APCB_TOKEN_UID_MEMORYUDIMMCAPABLE",
        0x3D1F_B3FF => "APCB_TOKEN_UID_CBS_DBG_MEM_EARLY_PAGE_ACTIVATE_DDR4",
        0x3D93_6D28 => "APCB_TOKEN_UID_CCD15_BITMAP_DOWN_CORE_CTRL",
        0x3D9B_7D7B => "APCB_TOKEN_UID_DF_PCI_MMIO_SIZE",
        0x3E7C_51F8 => "APCB_TOKEN_UID_DRAM_ADDRESS_COMMAND_PARITY_RETRY",
        0x3E7D_5274 => "APCB_TOKEN_UID_FCH_ROM3_BASE_HIGH",
        0x3EE0_0E21 => "APCB_TOKEN_UID_CBS_CMN_MEM_OVERCLOCK_DIMM_CONFIG_CHECK",
        0x3EE8_9212 => "APCB_TOKEN_UID_MEM_T_WRWR_SCDLR_3DS_4800_WA_EN",
        0x3F30_7CB3 => "APCB_TOKEN_UID_DF_4LINK_MAX_XGMI_SPEED",
        0x3F7F_8A94 => "APCB_TOKEN_UID_AOD_CCD0_CORE_CTRL",
        0x4136_CE56 => "APCB_TOKEN_UID_MEM_REFRESH_MANAGEMENT_DDR",
        0x416F_F232 => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S1_L3",
        0x419A_9D4F => "APCB_TOKEN_UID_ESPI_MMIORANGE3_BASE",
        0x4221_6E4B => "APCB_TOKEN_UID_CBS_CMN_MEM_UECC_RETRY_DDR4",
        0x428E_69D3 => "APCB_TOKEN_UID_MEM_PMIC_REG_27",
        0x4310_D2C7 => "APCB_TOKEN_UID_FCH_I2C5_SDA_RX_HOLD",
        0x4474_D416 => "APCB_TOKEN_UID_MEM_MBIST_AGGR_STATIC_LANE_VAL",
        0x448E_8DF2 => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_FCLK_FREQUENCY_VALUE",
        0x44D4_0026 => "APCB_TOKEN_UID_DRAMDOUBLEREFRESHRATE",
        0x44D5_B1BE => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_A_RD_PTR_MP0_DDR4",
        0x4596_0E91 => "APCB_TOKEN_UID_CPU_CCX_P0_VID",
        0x468D_2CFA => "APCB_TOKEN_UID_BMC_LEGACY_IO_ENABLE",
        0x4692_0968 => "APCB_TOKEN_UID_ENABLEBANKGROUPSWAP",
        0x46D9_7109 => "APCB_TOKEN_UID_MEM_CTRLLER_PMU_PATTERN_BITS_CTRL_DDR4",
        0x4736_DAF9 => "APCB_TOKEN_UID_FOURTH_PCIE_LINK_PORT_PRESENT",
        0x4756_B308 => "APCB_TOKEN_UID_AOD_CCD4_CORE_CTRL",
        0x47D5_B872 => "APCB_TOKEN_UID_AOD_CCD6_CORE_CTRL",
        0x4825_4F73 => "APCB_TOKEN_UID_ENABLECHANNELINTLV",
        0x4895_9473 => "APCB_TOKEN_UID_MEM_DATA_POISON",
        0x4907_B13A => "APCB_TOKEN_UID_MEM_UECC_RETRY_EN_DDR",
        0x4963_9134 => "APCB_TOKEN_UID_DF_SYNC_FLOOD_PROP",
        0x4971_4C55 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRFC_DDR4",
        0x4A05_C5E2 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRFC4_DDR4",
        0x4A0B_4129 => "APCB_TOKEN_UID_MEM_SPECIFIC_VENDOR_DIE_CACS_WA",
        0x4A8A_FE9F => "APCB_TOKEN_UID_TECSINTCTRL_DDR",
        0x4AF3_DE3C => "APCB_TOKEN_UID_UECC_RETRY",
        0x4AFF_CFBF => "APCB_TOKEN_UID_DF_XGMI_TRAINING_ERR_MASK",
        0x4B0A_BA01 => "APCB_TOKEN_UID_CCD9_BITMAP_DOWN_CORE_CTRL",
        0x4B7F_A6A4 => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_MEMCLK_FREQUENCY_VALUE",
        0x4B99_3A83 => "APCB_TOKEN_UID_CONSOLE_OUT_BOOT_MODE",
        0x4CAD_640C => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_VDDCR_SOC_VID",
        0x4D0C_053F => "APCB_TOKEN_UID_CBS_CMN_MEM_MBIST_TESTMODE",
        0x4D6A_DFE4 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_6",
        0x4D7E_0206 => "APCB_TOKEN_UID_MEM_MBIST_TGT_STATIC_LANE_VAL",
        0x4DE9_DD1F => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWRWR_SC_DDR4",
        0x4E2E_DC1B => "APCB_TOKEN_UID_MEM_MBIST_DATA_EYE_TYPE",
        0x4EA0_8B9D => "APCB_TOKEN_UID_MEM_PATROL_SCRUB_DDR",
        0x4FC9_F17E => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWR_DDR4",
        0x506C_4570 => "APCB_TOKEN_UID_ESPI_IORANGE0_SIZE",
        0x50A6_D6CA => "APCB_TOKEN_UID_CBS_CMN_MEM_ADDRESS_HASH_RM_DDR4",
        0x50B2_D463 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRRD_S_DDR4",
        0x5174_F4A0 => "APCB_TOKEN_UID_CONFIG_XGMI_CRC_SCALE",
        0x5243_AF4A => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L0_P23",
        0x530B_B305 => "APCB_TOKEN_UID_AOD_CCD_CORE_CTRL",
        0x532E_B058 => "APCB_TOKEN_UID_DF_XGMI_PRESET_P15",
        0x53BA_449B => "APCB_TOKEN_UID_DF_3LINK_MAX_XGMI_SPEED",
        0x540B_ADF3 => "APCB_TOKEN_UID_MEM_DRFM_BRC_DDR",
        0x545D_7662 => "APCB_TOKEN_UID_FCH_IC_SDA_HOLD_OVERRIDE",
        0x5495_4BA4 => "APCB_TOKEN_UID_FCH_SATA_3_ENABLE",
        0x5522_05A3 => "APCB_TOKEN_UID_MEM_HEALING_BIST_ENABLE_BITMASK_DDR",
        0x5537_2EFE => "APCB_TOKEN_UID_MEM_SPD_READ_RETRY_COUNT_ON_CRC_FAILURE",
        0x5587_6720 => "APCB_TOKEN_UID_CCX_SEV_ASID_COUNT",
        0x55CE_1C39 => "APCB_TOKEN_UID_CBS_DF_CMN_SYNC_FLOOD_PROP",
        0x5687_D670 => "APCB_TOKEN_UID_CBS_CMN_MEM_DFI_MRL_MARGIN_DDR4",
        0x56B9_3947 => "APCB_TOKEN_UID_ENABLEMEMPSTATE",
        0x5712_2E99 => "APCB_TOKEN_UID_MEM_MBIST_AGGR_STATIC_LANE_SEL_ECC",
        0x5782_D479 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWTR_L_DDR4",
        0x57C2_6E65 => "APCB_TOKEN_UID_CCD6_BITMAP_DOWN_CORE_CTRL",
        0x57DD_F512 => "APCB_TOKEN_UID_UMAALIGNMENT",
        0x5807_7CCD => "APCB_TOKEN_UID_ESPI_CLOCK",
        0x5831_DE1A => "APCB_TOKEN_UID_ESPI_MMIORANGE2_BASE",
        0x58BF_5D3E => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_RTT_PARK_DDR4",
        0x58CC_D28A => "APCB_TOKEN_UID_MEM_MBIST_READ_DATA_EYE_TIMING_STEP",
        0x58FE_AFC0 => "APCB_TOKEN_UID_CCX_L3_XI_PREFETCH_REQ_THROTTLE_LO_INCR",
        0x592C_B3CA => "APCB_TOKEN_UID_AMPENABLE",
        0x5932_92BE => "APCB_TOKEN_UID_CBS_CMN_MEM_OVERCLOCK_DDR4",
        0x5935_020F => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_A_RD_PTR_MP1_CTL_DDR4"
        }
        0x5945_93C1 => "APCB_TOKEN_UID_FCH_I3C2_SDA_HOLD",
        0x5966_63AC => "APCB_TOKEN_UID_PCIE_RESET_GPIO_PIN_SELECT",
        0x5985_083A => "APCB_TOKEN_UID_ROLLWINDOWDEPTH",
        0x5988_CFA6 => "APCB_TOKEN_UID_MEM_MBIST_PATTERN_SELECT_DDR",
        0x598E_8661 => "APCB_TOKEN_UID_CBS_CMN_MEM_DATA_POISONING_DDR4",
        0x5999_4737 => "APCB_TOKEN_UID_ESPI_DATA_SELECTION",
        0x59FB_8396 => "APCB_TOKEN_UID_AOD_CCD14_CORE_CTRL",
        0x5AA5_8BB8 => "APCB_TOKEN_UID_DF_RMP_COVER_64B_MMIO",
        0x5B08_2A2B => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRC_DDR4",
        0x5B10_198C => "APCB_TOKEN_UID_AUTOREFMODE",
        0x5B8F_861D => "APCB_TOKEN_UID_SOLDERDOWNDRAM",
        0x5BFB_50B8 => "APCB_TOKEN_UID_CBS_CMN_MEM_MBIST_SUB_TEST",
        0x5C22_C08A => "APCB_TOKEN_UID_DF_XGMI_PRESET_P12",
        0x5C26_F15B => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWR_CTRL_DDR4",
        0x5CAA_A37B => "APCB_TOKEN_UID_I2C_I3C_SMBUS_5",
        0x5DDD_7698 => "APCB_TOKEN_UID_DF_ENHANCED_PARTIAL_WRITE_TO_SAME_ADDR",
        0x5E0B_AD65 => "APCB_TOKEN_UID_MEM_REDIRECT_SCRUB_DDR",
        0x5E36_7ACA => "APCB_TOKEN_UID_MEM_TIMING_TRAS_DDR",
        0x5E71_E6D8 => "APCB_TOKEN_UID_LIMITMEMORYTOBELOW1TB",
        0x5EE1_C406 => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_A_RD_PTR_MP0_CTL_DDR4"
        }
        0x5EE8_9158 => "APCB_TOKEN_UID_CPU_CCX_P0_FID",
        0x5EF9_2FB0 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TCKE_DDR4",
        0x5F1D_E498 => "APCB_TOKEN_UID_MEM_ECC_EN_DDR",
        0x6061_EDCE => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L3_P01",
        0x60B1_FE08 => "APCB_TOKEN_UID_DF_PF_PDR_MODE",
        0x6130_DE1E => "APCB_TOKEN_UID_CCD12_BITMAP_DOWN_CORE_CTRL",
        0x6137_CFD6 => "APCB_TOKEN_UID_MEM_PMIC_REG_29",
        0x6274_27BD => "APCB_TOKEN_UID_MEM_TIMING_TRDRDSD_DDR",
        0x6301_BD18 => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_DATA_SCRAMBLE_DDR4",
        0x632A_9B05 => "APCB_TOKEN_UID_ESPI_IORANGE2_BASE",
        0x6387_09E6 => "APCB_TOKEN_UID_DF_CXL_MEM_INTERLEAVING",
        0x6414_D160 => "APCB_TOKEN_UID_ENABLEBANKSWIZZLE",
        0x647D_7662 => "APCB_TOKEN_UID_RCD_PARITY",
        0x6537_0189 => "APCB_TOKEN_UID_CCX_P0_VID",
        0x6566_D661 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L3_P01",
        0x6570_EACE => "APCB_TOKEN_UID_ENABLE_VGA_PROGRAM",
        0x6574_B2C0 => "APCB_TOKEN_UID_DF_INVERT_DRAM_MAP",
        0x6597_C573 => "APCB_TOKEN_UID_DF_PROBE_FILTER",
        0x65CB_A8A3 => "APCB_TOKEN_UID_CXL_MEMORY_ONLINE_OFFLINE",
        0x6649_F4D1 => "APCB_TOKEN_UID_MEM_CTRLLER_MR6_VREF_DQ_DDR4",
        0x668A_C7E7 => "APCB_TOKEN_UID_MEM_RTT_NOM_RD_DDR",
        0x66F1_625A => "APCB_TOKEN_UID_DF_CXL_SUBLINK_INTERLEAVING",
        0x6816_F949 => "APCB_TOKEN_UID_MEM_SPD_READ_OPTIMIZATION_DDR4",
        0x6831_8493 => "APCB_TOKEN_UID_GROUP_D_PLATFORM",
        0x6844_4D72 => "APCB_TOKEN_UID_CBS_CMN_MEM_GEAR_DOWN_MODE_DDR4",
        0x686B_845E => "APCB_TOKEN_UID_DF_FREEZE_MODULE_ON_ERROR",
        0x68CA_ED33 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L1_P01",
        0x6904_3EE0 => "APCB_TOKEN_UID_GMI_SUB_TX_RX",
        0x6931_8E90 => "APCB_TOKEN_UID_ODTSCMDTHROTCYC",
        0x69A4_3D9B => "APCB_TOKEN_UID_DF_CXL_NPS",
        0x69EC_8C7E => "APCB_TOKEN_UID_ESPI_DATA_SEL_GPIO_OUTPUT",
        0x6A05_8CA4 => "APCB_TOKEN_UID_CMOS_CLEAR_ENABLE_MEM_RESTORE",
        0x6A13_3AC5 => "APCB_TOKEN_UID_MEMHOLEREMAPPING",
        0x6A59_4A63 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRDRD_SC_L_DDR4",
        0x6A67_00FD => "APCB_TOKEN_UID_CCX_PPIN_OPT_IN",
        0x6AD7_647F => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRDRD_SD_DDR4",
        0x6B49_2DDA => "APCB_TOKEN_UID_CCX_P0_FID",
        0x6BB1_ACF9 => "APCB_TOKEN_UID_MAX_WRITE_CRC_ERROR_REPLAY",
        0x6BB6_2844 => "APCB_TOKEN_UID_MEM_PMIC_REG_2D",
        0x6BD3_2F1C => "APCB_TOKEN_UID_DF_XGMI_ENCRYPT",
        0x6BD7_0482 => "APCB_TOKEN_UID_MEM_RESTORE_VALID_DAYS",
        0x6C0B_F689 => "APCB_TOKEN_UID_MEM_RTT_PARK_DQS_P1_DDR",
        0x6C4C_CF38 => "APCB_TOKEN_UID_MEM_PS_ERROR_HANDLING",
        0x6C95_D783 => {
            "APCB_TOKEN_UID_MEM_CTRLLER_CPU_VREF_TRAINING_SEED_CTRL_DDR4"
        }
        0x6CA6_918B => "APCB_TOKEN_UID_DF_ENHANCED_PARTIAL_WRITE",
        0x6CB9_DD13 => "APCB_TOKEN_UID_CCX_L3_XI_PREFETCH_REQ_THROTTLE_EN",
        0x6CD3_6DBE => "APCB_TOKEN_UID_MEM_OC_VDDIO_CONTROL",
        0x6D17_233F => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S0_L1",
        0x6D8E_4884 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRFC2_CTRL_DDR4",
        0x6DD8_BD2E => "APCB_TOKEN_UID_I2C_I3C_SMBUS_8",
        0x6E6B_60F7 => "APCB_TOKEN_UID_MEM_CTRLLER_POWER_DOWN_EN_DDR",
        0x6F81_A115 => "APCB_TOKEN_UID_ENABLECHIPSELECTINTLV",
        0x6F8D_F93F => "APCB_TOKEN_UID_MEM_VENDOR_DDR5600_REMOVE_PMU_DLL_RESET",
        0x7015_8376 => "APCB_TOKEN_UID_CCD7_BITMAP_DOWN_CORE_CTRL",
        0x7109_4904 => "APCB_TOKEN_UID_DF_SPF_WAY_CTRL",
        0x7142_8092 => "APCB_TOKEN_UID_CONFIGURE_SECOND_PCIE_LINK",
        0x7246_00AC => "APCB_TOKEN_UID_MEM_RCD_SPECIFIC_VENDOR_RETRY",
        0x7295_8E2C => "APCB_TOKEN_UID_MEM_OC_VDDIO_CONTROL_ENFORCE_ON",
        0x72BA_A0F6 => "APCB_TOKEN_UID_MEM_PMIC_REG_23",
        0x72BF_1CDF => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L1_P23",
        0x7342_FC94 => "APCB_TOKEN_UID_MEM_MAX_WRITE_CRC_ERROR_REPLAY",
        0x7368_D8E1 => "APCB_TOKEN_UID_MEM_X4_WRITEBACK_SUPPRESSION_DDR",
        0x7436_2038 => "APCB_TOKEN_UID_CPU_WDT_EN",
        0x7451_3DF3 => "APCB_TOKEN_UID_FCH_USB_SSID",
        0x7452_18AD => "APCB_TOKEN_UID_MEM_MBIST_AGGR_STATIC_LANE_SEL_L32",
        0x74A0_8BEC => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_WRITE_CRC_ERROR_MAX_REPLAY_DDR4"
        }
        0x7509_87BC => "APCB_TOKEN_UID_MEM_WR_CRC_EN_DDR",
        0x7595_65C9 => "APCB_TOKEN_UID_SCAN_DUMP_DEBUG_ENABLE",
        0x75A3_9C7F => "APCB_TOKEN_UID_FCH_USB_SVID",
        0x75C8_500B => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_UCLK_FREQUENCY",
        0x7627_CB6D => "APCB_TOKEN_UID_MEM_CPU_VREF_RANGE",
        0x7636_900E => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRDWR_DDR4",
        0x76EC_F33F => "APCB_TOKEN_UID_DF_XGMI_PRESET_P14",
        0x7762_A4EF => "APCB_TOKEN_UID_ESPI_CLOCK_PIN_SELECTION",
        0x77A2_B63A => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_MAPPING_BANK_INTERLEAVE_DDR4"
        }
        0x77AF_3F93 => "APCB_TOKEN_UID_MEM_TIMING_TWRRD_DDR",
        0x77E4_1D2A => "APCB_TOKEN_UID_UMAABOVE4G",
        0x77E6_F2C9 => "APCB_TOKEN_UID_MEM_MBIST_AGGR_STATIC_LANE_CTRL",
        0x784D_51D0 => "APCB_TOKEN_UID_FCH_USB_2_ENABLE",
        0x78EC_AB2F => "APCB_TOKEN_UID_MEM_PMIC_SWA_SWB_VDDCORE_DDR",
        0x7901_6F87 => "APCB_TOKEN_UID_AOD_CCD3_CORE_CTRL",
        0x7915_D708 => "APCB_TOKEN_UID_CBS_CMN_CLDOVDD_PVOLTAGE",
        0x7963_3632 => "APCB_TOKEN_UID_THIRD_PCIE_LINK_SPEED",
        0x796F_2C65 => "APCB_TOKEN_UID_MEM_TIMING_TRDRDSCL_DDR",
        0x7A2B_20AE => "APCB_TOKEN_UID_MEM_ADDRESS_HASH_BANK_2_COL_XOR",
        0x7A4F_A9ED => "APCB_TOKEN_UID_DF_PCI_MMIO_BASE",
        0x7B15_9478 => "APCB_TOKEN_UID_AOD_CCD15_CORE_CTRL",
        0x7B17_577C => "APCB_TOKEN_UID_MEM_DRAM_SURVIVES_WARM_RESET_DDR",
        0x7B3D_1F75 => "APCB_TOKEN_UID_DF_SAVE_RESTORE_MEM_ENCRYPT",
        0x7BBE_9AF1 => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_CAD_BUS_CS_ODT_DRV_STREN_DDR4"
        }
        0x7C61_C187 => "APCB_TOKEN_UID_MEMORYSODIMMCAPABLE",
        0x7D1C_6E46 => "APCB_TOKEN_UID_MEM_CTRLLER_WR_CRC",
        0x7D36_9DBC => "APCB_TOKEN_UID_IGNORESPDCHECKSUM",
        0x7D6B_8E95 => "APCB_TOKEN_UID_DF_CS_TCB_DRAM_TRACE",
        0x7DCB_2DA5 => "APCB_TOKEN_UID_MEM_MBIST_EN_DDR",
        0x7E23_FE78 => "APCB_TOKEN_UID_CBS_CMN_MEM_RCD_PARITY_DDR4",
        0x7E60_69C5 => "APCB_TOKEN_UID_DXIO_PHY_PARAM_IQOFC",
        0x7EF1_1128 => "APCB_TOKEN_UID_MEM_BANK_SWAP_MODE_DDR",
        0x7F42_A6FF => "APCB_TOKEN_UID_MEM_RTT_NOM_WR_P0_DDR",
        0x7F87_7269 => "APCB_TOKEN_UID_MEM_TIMING_TRC_DDR",
        0x809E_089B => "APCB_TOKEN_UID_MEM_TIMING_TCWL_DDR",
        0x811F_7FBD => "APCB_TOKEN_UID_I2C_I3C_SMBUS_0",
        0x8172_6666 => "APCB_TOKEN_UID_MEMORYRDIMMCAPABLE",
        0x8188_0D15 => "APCB_TOKEN_UID_MEM_MBIST_TGT_STATIC_LANE_SEL_L32",
        0x81A7_9E2F => "APCB_TOKEN_UID_FCH_SATA_5_ENABLE",
        0x8239_B491 => "APCB_TOKEN_UID_CCX_CORE_CTRL",
        0x82B0_BF4E => "APCB_TOKEN_UID_CCX_FP512",
        0x8360_33C6 => "APCB_TOKEN_UID_MEM_RD_CRC_EN_DDR",
        0x83CF_6A10 => "APCB_TOKEN_UID_CCX_P0_SETTING",
        0x8465_73F9 => "APCB_TOKEN_UID_BMC_SOCKET_NUMBER",
        0x847C_521B => {
            "APCB_TOKEN_UID_MEM_CHANNEL_DISABLE_FLOAT_POWER_GOOD_DDR"
        }
        0x84EF_2C57 => "APCB_TOKEN_UID_ESPI_CS_SELECTION",
        0x854E_F3F3 => "APCB_TOKEN_UID_CMOS_CLEAR_TRIGGER_APCB_RECOVERY",
        0x8614_0D77 => "APCB_TOKEN_UID_MEM_DATA_POISONING_DDR",
        0x867C_9E37 => "APCB_TOKEN_UID_MEM_PMIC_SWD_VPP_DDR",
        0x86E6_A99A => "APCB_TOKEN_UID_MEM_TIMING_TWRWRSCL_DDR",
        0x86ED_48B5 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRFC_CTRL_DDR4",
        0x8723_750F => "APCB_TOKEN_UID_SECOND_PCIE_LINK_SPEED",
        0x8738_783C => "APCB_TOKEN_UID_MEM_CTRLLER_MR6_VREF_DQ_CTRL_DDR4",
        0x8795_8B5A => "APCB_TOKEN_UID_ESPI_ABL_INIT_ENABLE",
        0x87B6_D2D4 => "APCB_TOKEN_UID_MEM_SPD_VERIFY_CRC",
        0x87E5_BF5E => "APCB_TOKEN_UID_MEM_PR_TRAIN_EN_DDR",
        0x87EE_0442 => "APCB_TOKEN_UID_PSP_SYSTEM_TPM_ALG_SMX",
        0x87FF_12B7 => "APCB_TOKEN_UID_FCH_SATA_1_ENABLE",
        0x8804_70FA => "APCB_TOKEN_UID_FCH_USB_0_ENABLE",
        0x886B_0463 => "APCB_TOKEN_UID_DF_FINE_THROT_LIGHT",
        0x8882_B2FE => "APCB_TOKEN_UID_CCX_L3_XI_PREFETCH_REQ_THROTTLE_HI_INCR",
        0x88B9_F33B => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRTP_DDR4",
        0x88BD_40C2 => "APCB_TOKEN_UID_ECCSYNCFLOOD",
        0x8925_1A4E => "APCB_TOKEN_UID_MEM_TIMING_TRRDS_DDR",
        0x8A10_9D3F => "APCB_TOKEN_UID_GNB_FCLK_OC_FLAG",
        0x8B45_D00A => "APCB_TOKEN_UID_ESPI_IORANGE2_SIZE",
        0x8B79_4F2B => "APCB_TOKEN_UID_FCH_SATA_7_ENABLE",
        0x8B8B_9F43 => "APCB_TOKEN_UID_CCX_LUL",
        0x8C0B_2DE9 => "APCB_TOKEN_UID_PCIE_RESET_PIN_SELECT",
        0x8D3A_B10E => "APCB_TOKEN_UID_CBS_CMN_MEM_SPD_READ_OPTIMIZATION_DDR4",
        0x8D67_F9E4 => "APCB_TOKEN_UID_MEM_DATA_CTRL_DATA_SCRAMBLE_EN_DDR",
        0x8DCD_7792 => "APCB_TOKEN_UID_AOD_CCD13_CORE_CTRL",
        0x8E27_5326 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_2",
        0x8E49_3E5F => "APCB_TOKEN_UID_DF_UMC_CXL_MIXED_INTERLEAVED_MODE",
        0x8E4B_DAD7 => {
            "APCB_TOKEN_UID_MEM_MBIST_DATA_EYE_EXECUTION_REPEAT_COUNT"
        }
        0x8EA3_BD2A => "APCB_TOKEN_UID_THIRD_PCIE_LINK_START_LANE",
        0x8EB0_07CF => "APCB_TOKEN_UID_MEM_MAX_DIMM_STAGGER_DDR",
        0x8EC6_1B06 => "APCB_TOKEN_UID_THIRD_PCIE_LINK_END_LANE",
        0x8EE6_E78F => "APCB_TOKEN_UID_MEM_MBIST_DATAEYE_SILENT_EXECUTION_DDR",
        0x8F30_5604 => "APCB_TOKEN_UID_MEM_PRINT_SOCKET1_TRAINING_LOG",
        0x8F84_DCB4 => "APCB_TOKEN_UID_DISREFCMDTHROTCNT",
        0x8FB9_8529 => "APCB_TOKEN_UID_DF_BOTTOMIO",
        0x8FD5_A3D2 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWRRD_DDR4",
        0x900B_0A9F => "APCB_TOKEN_UID_DF_CDMA_CS_CFGA4_B7",
        0x902D_0192 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L3_P23",
        0x903C_5DCD => "APCB_TOKEN_UID_MEM_CIPHERTEXT_HIDE_EN_DDR",
        0x9050_39D0 => "APCB_TOKEN_UID_MEM_AUTOECS_IN_SELF_REFRESH_DDR",
        0x909D_9E12 => "APCB_TOKEN_UID_MEM_CTRLLER_PMU_TRAIN_DFE_DDR",
        0x911F_6B4F => "APCB_TOKEN_UID_MEM_PMIC_REG_2B",
        0x9136_4DC6 => "APCB_TOKEN_UID_MEM_TIMING_TRDRDSC_DDR",
        0x9137_1469 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWRWR_SC_L_CTRL_DDR4",
        0x9147_E823 => "APCB_TOKEN_UID_MEM_PR_INTERVAL_DDR",
        0x91B6_2B88 => "APCB_TOKEN_UID_FCH_SATA_ENABLE",
        0x91D2_1E3F => "APCB_TOKEN_UID_MEM_ADDRESS_HASH_CS_DDR",
        0x9226_78F0 => "APCB_TOKEN_UID_CXL_RESET_PIN_SELECT_VALUE",
        0x9258_CF45 => "APCB_TOKEN_UID_DF_CAKE_CRC_THRESH_PERF_BOUNDS",
        0x92FE_CF1C => "APCB_TOKEN_UID_CBS_CMN_MEM_OVERCLOCK_FAIL_CNT",
        0x93CA_7EA3 => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_IOD_VDDG_VOLTAGE",
        0x941A_92D4 => "APCB_TOKEN_UID_DISABLE_NVDIMM_N_FEATURE",
        0x9445_1A4B => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_WR_CRC_EN_DDR4",
        0x95DC_6839 => "APCB_TOKEN_UID_FCH_CONSOLE_OUT_SERIAL_PORT_IO",
        0x9617_6308 => "APCB_TOKEN_UID_ISCAPSULEMODE",
        0x9666_4127 => "APCB_TOKEN_UID_CPU_SYNC_FLOOD_ON_MCA",
        0x9672_50AB => "APCB_TOKEN_UID_MEM_PMIC_REG_2E",
        0x96DF_25CA => "APCB_TOKEN_UID_MEM_MBIST_TESTMODE_DDR",
        0x9702_04A2 => "APCB_TOKEN_UID_MEM_MAX_RCD_PARITY_ERROR_REPLAY",
        0x973C_EADD => "APCB_TOKEN_UID_SECOND_PCIE_LINK_PORT_PRESENT",
        0x974E_8E7C => "APCB_TOKEN_UID_DRAMDOUBLEREFRESHRATEEN",
        0x97E5_A97A => "APCB_TOKEN_UID_AOD_CCD7_CORE_CTRL",
        0x97EB_3A92 => "APCB_TOKEN_UID_DF_CLEAN_VIC_FTI_CMD_BAL",
        0x98AC_A5B4 => "APCB_TOKEN_UID_MEM_DATA_SCRAMBLE",
        0x98BA_12F7 => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S1_L1",
        0x9963_9EE4 => "APCB_TOKEN_UID_SCRUBICRATE",
        0x99AC_D54C => "APCB_TOKEN_UID_ESPI_IO80_ENABLE",
        0x99B0_4933 => "APCB_TOKEN_UID_MEM_TIMING_TWRWRSD_DDR",
        0x99EB_EEE9 => "APCB_TOKEN_UID_DF_CXL_SPECULATIVE_READS_ENABLE",
        0x9ADD_DD6B => "APCB_TOKEN_UID_SCRUBDRAMRATE",
        0x9BF8_5C70 => "APCB_TOKEN_UID_MEM_HEALING_BIST_REPAIR_TYPE_DDR",
        0x9C6D_6993 => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_DRAM_ECC_EN_DDR4",
        0x9C73_6D3C => "APCB_TOKEN_UID_FCH_I2C2_SDA_TX_HOLD",
        0x9C79_0F4B => "APCB_TOKEN_UID_BMC_LINK_SPEED",
        0x9CB5_15E9 => {
            "APCB_TOKEN_UID_CCX_L3_XI_PREFETCH_REQ_THROTTLE_HI_THRESH"
        }
        0x9CC1_1046 => "APCB_TOKEN_UID_CBS_CMN_MEM_DATA_BUS_CONFIG_CTL_DDR4",
        0x9D35_337D => "APCB_TOKEN_UID_CBS_CMN_MEM_RX_DAT_CHN_DLY_DDR4",
        0x9DA2_94C2 => "APCB_TOKEN_UID_CCX_CPB",
        0x9DBE_C5AF => "APCB_TOKEN_UID_MEM_DRFM_DDR",
        0x9DC3_A759 => "APCB_TOKEN_UID_ESPI_IORANGE3_BASE",
        0x9E36_A9D4 => "APCB_TOKEN_UID_DISPLAY_PMU_TRAIN_RESULTS",
        0x9E48_FAD6 => "APCB_TOKEN_UID_MEM_CHANNEL_DISABLE_BITMASK_DDR",
        0x9E72_0EC8 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWRWR_DD_DDR4",
        0x9EB1_D9FC => "APCB_TOKEN_UID_ESPI_MMIORANGE3_SIZE",
        0x9F1D_6AC9 => "APCB_TOKEN_UID_CCD4_BITMAP_DOWN_CORE_CTRL",
        0xA003_B37A => "APCB_TOKEN_UID_GNB_ADDI_FEAT_L3_PERF_BIAS",
        0xA00D_4B57 => "APCB_TOKEN_UID_UMAVERSION",
        0xA01A_B8A0 => "APCB_TOKEN_UID_CBS_CMN_MEM_ADDRESS_HASH_CS_DDR4",
        0xA085_FAD9 => "APCB_TOKEN_UID_MEM_RTT_NOM_WR_DDR",
        0xA090_3F98 => "APCB_TOKEN_UID_FCH_CONSOLE_OUT_BASIC_ENABLE",
        0xA13E_A756 => "APCB_TOKEN_UID_AOD_CCD2_CORE_CTRL",
        0xA148_AB5F => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWRWR_SC_L_DDR4",
        0xA196_A838 => "APCB_TOKEN_UID_MEM_CS_INTERLEAVE_DDR",
        0xA1B7_1439 => "APCB_TOKEN_UID_ESPI_IORANGE0_BASE",
        0xA1E4_6AFC => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRDRD_DD_DDR4",
        0xA1FC_B94D => "APCB_TOKEN_UID_MEM_VENDOR_DDR6400_REMOVE_PMU_DLL_RESET",
        0xA29C_1CF9 => "APCB_TOKEN_UID_SWCMDTHROTEN",
        0xA2C7_7A9D => "APCB_TOKEN_UID_DF_TGT_REQ_GO",
        0xA2D6_55C8 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRP_DDR4",
        0xA31D_B44A => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_MEMCLK_FREQUENCY",
        0xA3B4_01F5 => "APCB_TOKEN_UID_FCH_SATA_2_ENABLE",
        0xA6C0_3643 => "APCB_TOKEN_UID_DF_IOM_TCB_DRAM_TRACE",
        0xA6E9_2CEE => "APCB_TOKEN_UID_MEM_MBIST_TGT_STATIC_LANE_SEL_ECC",
        0xA701_EEF7 => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_BANK_SWIZZLE_DDR4",
        0xA715_EE94 => "APCB_TOKEN_UID_MEM_TIMING_TRRDL_DDR",
        0xA72B_E1F6 => "APCB_TOKEN_UID_MEM_RTT_PARK_DQS_P0_DDR",
        0xA79E_1AD2 => "APCB_TOKEN_UID_FCH_I2C0_SDA_RX_HOLD",
        0xA7AE_5713 => "APCB_TOKEN_UID_XGMI_AC_DC_COUPLED_LINK",
        0xA7C3_3753 => "APCB_TOKEN_UID_CCX_MIN_SEV_ASID",
        0xA803_53D7 => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_RTT_WR_DDR4",
        0xA876_54BF => "APCB_TOKEN_UID_FOURTH_PCIE_LINK_END_LANE",
        0xA876_9655 => "APCB_TOKEN_UID_MEM_DRAM_VREF_RANGE",
        0xA89D_1BE8 => "APCB_TOKEN_UID_ENABLEBANKGROUPSWAPALT",
        0xA94A_3A01 => "APCB_TOKEN_UID_MEM_HEALING_BIST_MAX_BANK_FAILS_DDR",
        0xA95E_4B3B => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWRWR_SD_DDR4",
        0xAB4B_ABF4 => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_VDDP_VOLTAGE",
        0xABA4_CB4A => "APCB_TOKEN_UID_MEM_TIMING_TWTRL_DDR",
        0xAC6E_9728 => "APCB_TOKEN_UID_TECSINT_DDR",
        0xACAA_0899 => "APCB_TOKEN_UID_ESPI_IORANGE3_SIZE",
        0xAD13_F65E => "APCB_TOKEN_UID_POST_CODE_ONLY_ABL_LOG",
        0xAD48_41A2 => "APCB_TOKEN_UID_MEM_ADDR_XOR_AFTER_ECC_DDR",
        0xAD96_AA30 => "APCB_TOKEN_UID_DIMMTYPELPDDDR3CAPABLE",
        0xADC8_33E4 => "APCB_TOKEN_UID_PSP_SEV_DISABLE",
        0xADE7_9549 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_MODE",
        0xAE46_CEA4 => "APCB_TOKEN_UID_ABL_SERIAL_BAUD_RATE",
        0xAE65_07DA => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_BANK_GROUP_SWAP_ALT_DDR4"
        }
        0xAE7F_0DF4 => "APCB_TOKEN_UID_BMC_RCB_WRONG_ATTR_DIS",
        0xAEB3_F914 => "APCB_TOKEN_UID_ODTSEN",
        0xAEB8_4B12 => "APCB_TOKEN_UID_DF_PSTATE_MODE_SELECT",
        0xAF56_AFAA => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L1_P23",
        0xAF66_9F33 => "APCB_TOKEN_UID_MEM_MBIST_TGT_STATIC_LANE_SEL_U32",
        0xAF6D_3A6F => "APCB_TOKEN_UID_MEM_TRAINING_HDTCTRL",
        0xB051_E421 => "APCB_TOKEN_UID_RESERVED_DRAM_MODULE_DRTM",
        0xB0A3_7D17 => "APCB_TOKEN_UID_CCX_SMT_CTRL",
        0xB0B6_AD3E => "APCB_TOKEN_UID_DF3_XGMI2_LINK_CFG",
        0xB164_8033 => "APCB_TOKEN_UID_SECOND_PCIE_LINK_START_LANE",
        0xB189_447E => "APCB_TOKEN_UID_DXIO_PHY_PARAM_POLE",
        0xB194_0F25 => "APCB_TOKEN_UID_MEM_MBIST_HALT_ON_ERROR",
        0xB1BE_B194 => "APCB_TOKEN_UID_MEM_RTT_PARK_P1_DDR",
        0xB1D7_3FA2 => "APCB_TOKEN_UID_MEM_PMIC_SWA_SWB_VDDCORE_DDR_OVERRIDE",
        0xB22E_12F7 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRCDRD_DDR4",
        0xB241_BE44 => "APCB_TOKEN_UID_MEM_PMIC_SWC_VDDIO_DDR",
        0xB2AF_7696 => "APCB_TOKEN_UID_MEM_REDIRECT_SCRUB_LIMIT_DDR",
        0xB2D1_2C4E => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TCL_DDR4",
        0xB31A_FD41 => "APCB_TOKEN_UID_AOD_CCD1_CORE_CTRL",
        0xB331_378E => "APCB_TOKEN_UID_CBS_SYNC_SIGNATURE",
        0xB364_F33F => "APCB_TOKEN_UID_PSP_SFS_COSIGN_REQUIRED",
        0xB36B_7473 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TFAW_CTRL_DDR4",
        0xB384_0F07 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRCDWR_DDR4",
        0xB384_6DDF => "APCB_TOKEN_UID_MEM_ECSFEATURE_DDR",
        0xB398_DAA0 => "APCB_TOKEN_UID_SCRUBDCRATE",
        0xB418_0673 => "APCB_TOKEN_UID_FCH_I3C_SDA_HOLD_OVERRIDE",
        0xB41F_1A20 => "APCB_TOKEN_UID_FCH_ABL_APCB_BOARDID_ERROR_HALT",
        0xB424_AFF0 => "APCB_TOKEN_UID_CBS_CMN_MEM_DISABLE_NVDIMM_N_FEATURE",
        0xB46E_F9AB => "APCB_TOKEN_UID_MEM_MBIST_AGGRESSORS_DDR",
        0xB631_D11F => "APCB_TOKEN_UID_FCH_SATA_MSI",
        0xB666_1742 => "APCB_TOKEN_UID_APML_SBTSI_SLAVE_MODE",
        0xB88D_87DF => "APCB_TOKEN_UID_BMC_START_LANE",
        0xB88F_40C8 => "APCB_TOKEN_UID_MEM_PROC_ODT_DDR",
        0xB8A6_3EBA => "APCB_TOKEN_UID_MEM_DISPLAY_PMU_TRAINING_RESULT",
        0xB95E_0555 => "APCB_TOKEN_UID_MEMORYALLCLOCKSON",
        0xBB25_A54A => "APCB_TOKEN_UID_CCD5_BITMAP_DOWN_CORE_CTRL",
        0xBBB1_85A2 => "APCB_TOKEN_UID_ENABLEPOWERDOWN",
        0xBBC7_849A => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRC_CTRL_DDR4",
        0xBBEE_D68E => "APCB_TOKEN_UID_MEM_TIMING_TRFC1_DDR",
        0xBC3F_4EED => "APCB_TOKEN_UID_CBS_CMN_MEM_TSME_DDR4",
        0xBC52_E5F7 => "APCB_TOKEN_UID_MEM_SELF_REFRESH_EXIT_STAGGERING",
        0xBCE9_0051 => "APCB_TOKEN_UID_MEM_THERMAL_THROTTLE_DDR",
        0xBCF5_A2BD => "APCB_TOKEN_UID_MEM_SPD_SKIP_FIELD_VALIDATION",
        0xBD4A_6AFC => "APCB_TOKEN_UID_PMUTRAINMODE",
        0xBD5A_A3C6 => "APCB_TOKEN_UID_DXIO_VGA_API_ENABLE",
        0xBDBA_463D => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TCWL_DDR4",
        0xBE75_97D4 => "APCB_TOKEN_UID_MEM_SELF_HEAL_BIST_TIMEOUT",
        0xBE8B_EBCE => "APCB_TOKEN_UID_CBS_CMN_MEM_ADDR_CMD_PARITY_RETRY_DDR4",
        0xBFF0_0125 => "APCB_TOKEN_UID_UECC_RETRY_DDR4",
        0xBFFF_404B => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_RTT_NOM_DDR4",
        0xC027_9AE0 => "APCB_TOKEN_UID_SCRUBL3RATE",
        0xC033_C515 => "APCB_TOKEN_UID_MEM_ECS_WRITEBACK_SUPPRESSION_DDR",
        0xC073_6395 => "APCB_TOKEN_UID_ODTSCMDTHROTEN",
        0xC223_70F7 => "APCB_TOKEN_UID_MEM_RTT_WR_P1_DDR",
        0xC286_E57A => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_CCD_VDDG_VOLTAGE",
        0xC2B4_A7E9 => "APCB_TOKEN_UID_FCH_SATA_SSID",
        0xC2FB_EAFF => "APCB_TOKEN_UID_MEM_CTRLLER_PMU_PATTERN_BITS_DDR4",
        0xC2FF_DF14 => "APCB_TOKEN_UID_FCH_I3C1_SDA_HOLD",
        0xC325_AA87 => "APCB_TOKEN_UID_MEM_ADDRESS_HASH_RM_DDR",
        0xC336_F85F => "APCB_TOKEN_UID_FCH_SATA_4_ENABLE",
        0xC375_4DA2 => "APCB_TOKEN_UID_CONFIG_XGMI_CRC_THRESHOLD",
        0xC476_5F1F => "APCB_TOKEN_UID_MEM_DRV_IMP_DDR",
        0xC49E_23E3 => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S0_L3",
        0xC4F7_C913 => "APCB_TOKEN_UID_MEM_RCD_PARITY",
        0xC50E_790E => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L0_P23",
        0xC5BB_1DCC => "APCB_TOKEN_UID_FCH_I2C2_SDA_RX_HOLD",
        0xC5DE_4283 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_7",
        0xC5E7_8E21 => "APCB_TOKEN_UID_MEM_PMU_BIST_ALGORITHM_SELECT_DDR",
        0xC687_AE9F => "APCB_TOKEN_UID_DF_DBG_GLB_TH_EN",
        0xC6AC_DB37 => "APCB_TOKEN_UID_ENABLEMEMCLR",
        0xC6CE_DA5B => "APCB_TOKEN_UID_MEM_RAAMMT_DDR",
        0xC6F8_6640 => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_DEFAULT",
        0xC71A_49AA => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRDRD_SC_L_CTRL_DDR4",
        0xC738_9840 => "APCB_TOKEN_UID_MEM_CTRLLER_CPU_VREF_TRAINING_SEED_DDR4",
        0xC73A_7692 => "APCB_TOKEN_UID_DRAM_WRITE_CRC_ENABLE_AND_RETRY_LIMIT",
        0xC873_2E74 => "APCB_TOKEN_UID_MEM_RTT_WR_P0_DDR",
        0xC8B8_48A9 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L2_P01",
        0xC90B_1AEC => "APCB_TOKEN_UID_MEM_MEMORY_CLEAR_DDR",
        0xC9E9_A1C9 => "APCB_TOKEN_UID_MAX_PARITY_ERROR_REPLAY",
        0xCAED_3265 => "APCB_TOKEN_UID_FCH_SATA_0_ENABLE",
        0xCBAA_700B => "APCB_TOKEN_UID_FCH_USB_1_ENABLE",
        0xCBC2_C0DD => "APCB_TOKEN_UID_ACTION_ON_BIST_FAILURE",
        0xCC48_44F2 => "APCB_TOKEN_UID_MEM_RTT_NOM_RD_P0_DDR",
        0xCC83_F65F => "APCB_TOKEN_UID_MEMCLOCKVALUE",
        0xCCAE_84E7 => "APCB_TOKEN_UID_FCH_I3C_SDA_HOLD_SWITCH_DLY_TIMING",
        0xCCFB_CC5D => "APCB_TOKEN_UID_SMU_DPM_LEVEL_TRIMMING",
        0xCD7E_6983 => "APCB_TOKEN_UID_FCH_GPP_CLK_MAP",
        0xCDA6_1022 => "APCB_TOKEN_UID_MEM_MBIST_WRITE_DATA_EYE_VOLTAGE_STEP",
        0xCDC0_3E4E => "APCB_TOKEN_UID_POST_PACKAGE_REPAIR_ENABLE",
        0xCE01_76EF => "APCB_TOKEN_UID_DF_MEM_INTERLEAVING",
        0xCF16_A2FE => "APCB_TOKEN_UID_CCD1_BITMAP_DOWN_CORE_CTRL",
        0xCFCA_E1BD => "APCB_TOKEN_UID_CPU_WDT_TIMEOUT",
        0xD06D_BAFB => "APCB_TOKEN_UID_MEM_TARGET_SPEED_DDR",
        0xD109_1CD0 => "APCB_TOKEN_UID_PSP_ENABLE_DEBUG_MODE",
        0xD155_798A => "APCB_TOKEN_UID_MEM_TIMING_RCD_F0RC0F_NLADD_OVERRIDE",
        0xD19C_6E80 => "APCB_TOKEN_UID_DF_2LINK_MAX_XGMI_SPEED",
        0xD1A6_7522 => "APCB_TOKEN_UID_CCD14_BITMAP_DOWN_CORE_CTRL",
        0xD1DE_10BD => "APCB_TOKEN_UID_ESPI_MMIORANGE1_BASE",
        0xD1FA_6660 => "APCB_TOKEN_UID_MEM_TSME_ENABLE",
        0xD1FD_A98E => "APCB_TOKEN_UID_I2C_I3C_SMBUS_11",
        0xD232_E51C => "APCB_TOKEN_UID_BDAT_PRINT_DATA",
        0xD288_6DC9 => "APCB_TOKEN_UID_DF_CCD_BW_THROTTLE_LV",
        0xD324_08F4 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S1_L0_P01",
        0xD403_EA0E => "APCB_TOKEN_UID_CPU_FETCH_FROM_SPI_AP_BASE",
        0xD4A4_4517 => "APCB_TOKEN_UID_MEM_DRFM_HASH_DDR",
        0xD55E_9490 => "APCB_TOKEN_UID_SEC_I2C_VOLT_MODE",
        0xD5BC_5FC9 => "APCB_TOKEN_UID_BMC_DEVICE",
        0xD684_82B3 => "APCB_TOKEN_UID_MEM_FORCE_DATA_MASK_DISABLE_DDR4",
        0xD6C7_0B20 => "APCB_TOKEN_UID_CCD11_BITMAP_DOWN_CORE_CTRL",
        0xD6CA_D603 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L2_P01",
        0xD75D_DFBF => "APCB_TOKEN_UID_FCH_I2C3_SDA_TX_HOLD",
        0xD7D2_AAC5 => "APCB_TOKEN_UID_FCH_I3C3_SDA_HOLD",
        0xD7D5_6AA7 => "APCB_TOKEN_UID_CCD13_BITMAP_DOWN_CORE_CTRL",
        0xD7D7_6F0C => "APCB_TOKEN_UID_DF_CDMA",
        0xD869_0C08 => "APCB_TOKEN_UID_MEM_TIMING_TFAW_DDR",
        0xD8AD_C426 => "APCB_TOKEN_UID_CBS_CMN_MEM_CAD_BUS_CLK_DRV_STREN_DDR4",
        0xD902_5142 => "APCB_TOKEN_UID_MEM_MBIST_WRITE_DATA_EYE_TIMING_STEP",
        0xD922_71F3 => "APCB_TOKEN_UID_THIRD_PCIE_LINK_DEVICE",
        0xD98B_8639 => "APCB_TOKEN_UID_CBS_CMN_MEM_MBIST_AGGRESSORS",
        0xD9D2_97A6 => {
            "APCB_TOKEN_UID_FCH_CONSOLE_OUT_SERIAL_PORT_ESPI_CONTROLLER"
        }
        0xDAC3_46A1 => "APCB_TOKEN_UID_FCH_I2C4_SDA_RX_HOLD",
        0xDB04_7BEB => "APCB_TOKEN_UID_CBS_CMN_MEM_CAD_BUS_DRV_STREN_CTL_DDR4",
        0xDB22_DC8F => "APCB_TOKEN_UID_CBS_CMN_MEM_ADDRESS_HASHING_DDR4",
        0xDB3E_011A => "APCB_TOKEN_UID_MEM_DRAM_ECC_SYMBOL_SIZE_DDR",
        0xDB75_063F => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S1_L0",
        0xDB93_2B3E => "APCB_TOKEN_UID_DF_MEM_INTLV_PAGE_SIZE",
        0xDBC8_94B2 => "APCB_TOKEN_UID_DRAM_SURVIVES_WARM_RESET_DDR",
        0xDC10_777F => {
            "APCB_TOKEN_UID_CCX_L3_XI_PREFETCH_REQ_THROTTLE_MAX_LEVEL"
        }
        0xDC33_FF21 => "APCB_TOKEN_UID_PSP_ERROR_DISPLAY",
        0xDC84_BF34 => "APCB_TOKEN_UID_CBS_CMN_MEM_DFI_MRL_MARGIN_CTL_DDR4",
        0xDCEC_8FCB => "APCB_TOKEN_UID_SWCMDTHROTCYC",
        0xDD1D_6BB7 => "APCB_TOKEN_UID_MEM_DRAM_SCRUB_TIME_DDR",
        0xDD3A_D029 => "APCB_TOKEN_UID_PSP_MEASURE_CONFIG",
        0xDDB7_59DA => "APCB_TOKEN_UID_FCH_CONSOLE_OUT_ENABLE",
        0xDE09_C43B => "APCB_TOKEN_UID_DXIO_PHY_PARAM_VGA",
        0xDE1D_6178 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TFAW_DDR4",
        0xDEDE_0E09 => "APCB_TOKEN_UID_ECCREDIRECTION",
        0xDF25_3FE7 => "APCB_TOKEN_UID_MEM_RTT_PARK_DDR",
        0xDF97_C1C9 => "APCB_TOKEN_UID_AOD_CCD11_CORE_CTRL",
        0xE02D_F04B => "APCB_TOKEN_UID_SECOND_PCIE_LINK_MAX_PAYLOAD",
        0xE033_C709 => "APCB_TOKEN_UID_CBS_CMN_CLDO_VDDP_CTL",
        0xE04B_F348 => "APCB_TOKEN_UID_WRITE_TRAINING_BURST_LENGTH",
        0xE060_4CE9 => "APCB_TOKEN_UID_CBS_CMN_MEM_SPEED_DDR4",
        0xE09E_9104 => "APCB_TOKEN_UID_MEM_PMIC_SWC_VDDIO_DDR_OVERRIDE",
        0xE180_BC26 => "APCB_TOKEN_UID_FCH_I3C_PP_HCNT",
        0xE1CC_135E => "APCB_TOKEN_UID_MEM_MBIST_TGT_STATIC_LANE_CTRL",
        0xE1F7_3EAD => "APCB_TOKEN_UID_MEM_ETC_DDR",
        0xE229_1E4A => "APCB_TOKEN_UID_BOOT_TIME_POST_PACKAGE_REPAIR_ENABLE",
        0xE31F_1FCE => "APCB_TOKEN_UID_MEM_TIMING_TRCD_DDR",
        0xE532_5C7B => "APCB_TOKEN_UID_MEM_OVERCLOCK_FAIL_CNT",
        0xE535_19B1 => "APCB_TOKEN_UID_DF_XGMI_TXEQ_S0_L0_P01",
        0xE596_99AA => "APCB_TOKEN_UID_DF_FINE_THROT_HEAVY",
        0xE5AE_A7D3 => "APCB_TOKEN_UID_MEM_TIMING_TRTP_DDR",
        0xE68C_363D => "APCB_TOKEN_UID_DDRROUTEBALANCEDTEE",
        0xE6DF_D3DC => "APCB_TOKEN_UID_MEMORYQUADRANKCAPABLE",
        0xE6E3_505D => "APCB_TOKEN_UID_CXL_ENCRYPTION_ENABLE",
        0xE702_4A21 => "APCB_TOKEN_UID_PSP_STOP_ON_ERROR",
        0xE74C_FD9B => "APCB_TOKEN_UID_CBS_CMN_MEM_CTRLLER_PROC_ODT_DDR4",
        0xE756_2AB6 => "APCB_TOKEN_UID_MEM_SUBURGREFLOWERBOUND",
        0xE821_4FF8 => "APCB_TOKEN_UID_FCH_I2C4_SDA_TX_HOLD",
        0xE828_3B7A => "APCB_TOKEN_UID_DF_SDP_REQUEST_SYSTEM_ADDRESS",
        0xE8FD_E3B2 => "APCB_TOKEN_UID_NBIO_SATA_MODE",
        0xE94A_70C6 => "APCB_TOKEN_UID_MEM_PRINT_SOCKET1_PMU_MSGBLOCK",
        0xEB1B_26D3 => "APCB_TOKEN_UID_MEM_PMU_BIST_ALGORITHM_BITMASK_DDR",
        0xEB6A_9FE9 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TWTR_S_DDR4",
        0xEBDC_F0F1 => "APCB_TOKEN_UID_THIRD_PCIE_LINK_PORT_PRESENT",
        0xEBFC_2E67 => "APCB_TOKEN_UID_CXL_MEM_ISOLATION_EN",
        0xEC5A_C113 => "APCB_TOKEN_UID_MEM_TSOD_CMD_THR_5_DDR",
        0xED13_9DE8 => "APCB_TOKEN_UID_I2C_I3C_SMBUS_3",
        0xEDB5_E4C9 => "APCB_TOKEN_UID_PSP_SYSHUB_WDT_INTERVAL",
        0xEDBE_9A03 => "APCB_TOKEN_UID_MEM_RAA_DEC_REF_MULT_DDR",
        0xEDE8_930B => "APCB_TOKEN_UID_DF_PF_ORGANIZATION",
        0xEDF6_737B => "APCB_TOKEN_UID_MCAX_64_BANK_EN",
        0xEE9F_031C => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_VDDG_VOLTAGE",
        0xEEED_60BA => "APCB_TOKEN_UID_GPU_TRANSLATION_CACHE",
        0xEF3F_D18D => "APCB_TOKEN_UID_MEM_BOUNDED_FAULT_ECC_DDR",
        0xEF63_3B47 => "APCB_TOKEN_UID_DF_REQV_REQ_ND_IMB_THR",
        0xEF6C_F7B3 => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRFC2_DDR4",
        0xF01A_6A2C => "APCB_TOKEN_UID_FCH_I2C5_SDA_TX_HOLD",
        0xF051_E1C4 => "APCB_TOKEN_UID_MEM_TEMP_CONTROLLED_REFRESH_EN",
        0xF086_9ECA => "APCB_TOKEN_UID_MEM_TSME_ENABLE_DDR",
        0xF094_7E37 => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_UCLK_DIV1_MODE",
        0xF182_3F38 => "APCB_TOKEN_UID_CBS_CMN_GNB_SMU_FCLK_FREQUENCY",
        0xF18E_4011 => "APCB_TOKEN_UID_FCH_I2C1_SDA_RX_HOLD",
        0xF1E3_45D7 => "APCB_TOKEN_UID_MEM_PMIC_STAGGER_DDR",
        0xF27A_10F0 => "APCB_TOKEN_UID_PERFORMANCE_TRACING",
        0xF284_AD3F => "APCB_TOKEN_UID_APIC_MODE",
        0xF30D_142D => "APCB_TOKEN_UID_BMC_GEN2_TX_DEEMPHASIS",
        0xF402_F423 => "APCB_TOKEN_UID_MEM_TEMP_CONTROLLED_EXTENDED_REFRESH_EN",
        0xF494_3BAD => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_MBIST_PER_BIT_SLAVE_DIE_REPORT"
        }
        0xF576_8CEE => "APCB_TOKEN_UID_GNB_ADDI_FEAT_DSM_DETECTOR",
        0xF577_49D9 => "APCB_TOKEN_UID_DF_XGMI_INIT_PRESET_S0_L0",
        0xF650_89FD => "APCB_TOKEN_UID_MEM_TIMING_TWTRS_DDR",
        0xF691_B27F => "APCB_TOKEN_UID_CXL_GEN_SPEED",
        0xF6AC_A32E => "APCB_TOKEN_UID_FCH_I2C0_SDA_TX_HOLD",
        0xF6B9_15BF => "APCB_TOKEN_UID_DF_PCI_MMIO_HI_BASE",
        0xF77A_05F1 => "APCB_TOKEN_UID_MEM_ECC_DIS_ERR_INJECTION_DDR",
        0xF78C_9C14 => "APCB_TOKEN_UID_ESPI_IOMODE",
        0xF7BB_3451 => "APCB_TOKEN_UID_PCIE_RESET_CONTROL",
        0xF7CA_85CC => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_A_RD_PTR_MP1_DDR4",
        0xF91E_8072 => {
            "APCB_TOKEN_UID_CBS_CMN_MEM_CAD_BUS_ADDR_CMD_DRV_STREN_DDR4"
        }
        0xF9C5_87ED => "APCB_TOKEN_UID_DF_VC8_TRACING_TOK_ALLOC",
        0xFA35_F040 => "APCB_TOKEN_UID_ENABLEECCFEATURE",
        0xFA62_B04B => "APCB_TOKEN_UID_FCH_I3C0_SDA_HOLD",
        0xFA94_EE37 => "APCB_TOKEN_UID_BMC_INIT_BEFORE_DRAM",
        0xFAC9_F48F => "APCB_TOKEN_UID_MEM_MBIST_AGGR_STATIC_LANE_SEL_U32",
        0xFB01_40A8 => "APCB_TOKEN_UID_MEM_2X_REFRESH_THRESHOLD_DDR",
        0xFB13_97F4 => "APCB_TOKEN_UID_MEM_PMIC_REG_1B",
        0xFBB2_40FD => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRFC4_CTRL_DDR4",
        0xFBDA_D510 => "APCB_TOKEN_UID_MEM_RTT_PARK_P0_DDR",
        0xFC19_5E5C => "APCB_TOKEN_UID_MEM_TIMING_TCL_DDR",
        0xFC23_535E => "APCB_TOKEN_UID_CBS_CMN_MEM_TIMING_TRRD_L_DDR4",
        0xFC3F_2520 => "APCB_TOKEN_UID_BMC_LEGACY_IO_PORT_SIZE",
        0xFC56_0D7D => "APCB_TOKEN_UID_USERTIMINGMODE",
        0xFC88_C252 => "APCB_TOKEN_UID_FCH_I2C3_SDA_RX_HOLD",
        0xFCF0_3E05 => "APCB_TOKEN_UID_SMU_DPM_MP3_DEGRADE",
        0xFED2_F627 => "APCB_TOKEN_UID_ESPI_ALERT_MODE",
        0xFEDB_01F8 => "APCB_TOKEN_UID_MEMRESTORECTL",
        0xFF75_6025 => "APCB_TOKEN_UID_CBS_CMN_MEM_DIS_MEM_ERR_INJ",
        0xFFED_C3F7 => "APCB_TOKEN_UID_MEM_RTT_PARK_DQS_DDR",
        0xFFF6_2D7C => "APCB_TOKEN_UID_ESPI_KBC6064_ENABLE",
        0xFFF9_F34D => "APCB_TOKEN_UID_FCH_CONSOLE_OUT_SERIAL_PORT",
        0xFFFE_0B07 => "APCB_TOKEN_UID_DF_EXT_IP_SYNC_FLOOD_PROP",

        _ => return None,
    })
}

fn look_up_oxide(code: u32) -> Option<(&'static str, &'static str)> {
    Some(match code {
        // 0x1DE9_XXXX phbl
        0x1DE9_0001 => ("PHBLhello", "phbl has started"),
        0x1DE9_CA11 => ("PHBLcall", "phbl calling illumos kernel entry point"),
        0x1DE9_DEAD => ("PHBLhalted", "phbl has halted due to a panic"),

        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pmu_code() {
        let post = decode(0xea010a12);
        match post {
            PostCode::Pmu(pmu) => {
                assert_eq!(pmu.umc_channel, 0);
                assert_eq!(pmu.board_dimm, "C");
                assert_eq!(pmu.training_phase, 0xa);
                assert_eq!(pmu.progress_code, 0x12);
            }
            other => panic!("expected Pmu, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn bootloader_code() {
        let post = decode(0xaa000000);
        match post {
            PostCode::Bootloader(info) => {
                assert_eq!(info.source, "ASP FMC");
                assert_eq!(info.status, 0);
                assert_eq!(info.name, "BL_OK");
            }
            other => panic!("expected Bootloader, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn abl_known_code() {
        let post = decode(0xea00e002);
        match post {
            PostCode::Abl(abl) => {
                assert_eq!(abl.name, "TpProcMemBeforeSpdProcessing");
            }
            other => panic!("expected Abl, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn abl_unknown_code() {
        let post = decode(0xea00ffff);
        match post {
            PostCode::UnknownAbl(code) => assert_eq!(code, 0xea00ffff),
            other => panic!("expected UnknownAbl, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn acg_db_error_group() {
        let mut d = Decoder::new();
        let codes = [
            0xea000ace, 0xea001097, 0xea00e009, 0xea000001, 0xea000225,
            0xea000acf, 0xea00e009,
        ];
        let posts: Vec<PostCode> = codes.iter().map(|c| d.decode(*c)).collect();

        assert!(matches!(&posts[0], PostCode::Abl(a)
            if a.name == "TpAcgDbErrorStart"));
        assert!(matches!(&posts[1], PostCode::AcgDbError(e)
            if matches!(e.part, AcgDbErrorPart::TokenHigh(0x1097))));
        match &posts[2] {
            PostCode::AcgDbError(e) => match e.part {
                AcgDbErrorPart::Token { uid, name } => {
                    assert_eq!(uid, 0x1097e009);
                    assert_eq!(
                        name,
                        Some("APCB_TOKEN_UID_SECOND_PCIE_LINK_FUNCTION")
                    );
                }
                _ => panic!("expected Token"),
            },
            other => panic!("expected AcgDbError, got: {:?}", other.lines()),
        }
        assert!(matches!(&posts[3], PostCode::AcgDbError(e)
            if matches!(e.part, AcgDbErrorPart::TokenType(1))));
        assert!(matches!(&posts[4], PostCode::AcgDbError(e)
            if matches!(e.part, AcgDbErrorPart::Status(0x225))));
        assert!(matches!(&posts[5], PostCode::Abl(a)
            if a.name == "TpAcgDbErrorEnd"));
        // Outside a group the same value is an ordinary test point again.
        assert!(matches!(&posts[6], PostCode::Abl(a)
            if a.name == "TpProcMemDramMapping"));
    }

    #[test]
    fn acg_db_error_unknown_token() {
        let mut d = Decoder::new();
        d.decode(0xea000ace);
        d.decode(0xea001234);
        let lines = d.decode(0xea005678).lines();
        assert!(lines[1].contains("0x12345678"));
        assert!(lines[1].contains("unknown token"));
    }

    #[test]
    fn acg_db_error_interrupted() {
        let mut d = Decoder::new();
        d.decode(0xea000ace);
        d.decode(0xea001097);
        assert!(matches!(d.decode(0xee1000a0), PostCode::Bootloader(_)));
        assert!(matches!(d.decode(0xea00e009), PostCode::Abl(_)));
    }

    #[test]
    fn oxide_known_code() {
        let post = decode(0x1de90001);
        match post {
            PostCode::Oxide(info) => {
                assert_eq!(info.name, "PHBLhello");
            }
            other => panic!("expected Oxide, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn host_boot_stage_zero() {
        let post = decode(0x1de0b000);
        match post {
            PostCode::HostBootStage(info) => {
                assert_eq!(info.stage, 0);
                assert_eq!(info.code, 0x1de0b000);
            }
            other => panic!("expected HostBootStage, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn host_boot_stage_typical() {
        let post = decode(0x1de0b007);
        match post {
            PostCode::HostBootStage(info) => {
                assert_eq!(info.stage, 7);
            }
            other => panic!("expected HostBootStage, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn host_boot_stage_max() {
        let post = decode(0x1de0bfff);
        match post {
            PostCode::HostBootStage(info) => {
                assert_eq!(info.stage, 0xfff);
            }
            other => panic!("expected HostBootStage, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn host_boot_stage_lines() {
        let post = decode(0x1de0b042);
        let lines = post.lines();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("1de0b042"));
        assert!(lines[1].contains("66"));
        assert!(lines[1].contains("0x042"));
    }

    #[test]
    fn unknown_oxide_not_boot_stage() {
        // 0x1DE0_A000 is in the Oxide range but not a boot stage
        let post = decode(0x1de0a000);
        match post {
            PostCode::UnknownOxide(code) => assert_eq!(code, 0x1de0a000),
            other => panic!("expected UnknownOxide, got: {:?}", other.lines()),
        }
    }

    #[test]
    fn completely_unknown() {
        let post = decode(0x12345678);
        match post {
            PostCode::Unknown(code) => assert_eq!(code, 0x12345678),
            other => panic!("expected Unknown, got: {:?}", other.lines()),
        }
    }
}
