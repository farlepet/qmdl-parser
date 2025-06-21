use anyhow::{anyhow, bail, Result};
use chrono::{DateTime, TimeDelta, Utc};
use int_enum::IntEnum;

pub const QMDL_SEPARATOR: u8 = 0x7e;

/// QMDL diag command codes
///
/// Based on: https://cgit.osmocom.org/osmo-qcdiag/tree/src/protocol/diagcmd.h
#[repr(u8)]
#[derive(Debug, PartialEq, IntEnum)]
pub enum QmdlDiagCmdCode {
    VerNo = 0x00,
    Esn = 0x01,
    PeekB = 0x02,
    PeekW = 0x03,
    PeekD = 0x04,
    PokeB = 0x05,
    PokeW = 0x06,
    PokeD = 0x07,
    Outp = 0x08,
    OutpW = 0x09,
    Inp = 0x0a,
    InpW = 0x0b,
    Status = 0x0c,

    LogMask = 0x0f,
    Log = 0x10,
    NvPeek = 0x11,
    NvPoke = 0x12,
    BadCmd = 0x13,
    BadParam = 0x14,
    BadLength = 0x15,
    BadMode = 0x18,
    TaGraph = 0x19,
    Markov = 0x1a,
    MarkovReset = 0x1b,
    DiagVer = 0x1c,
    Timestamp = 0x1d,
    TaParam = 0x1e,
    Message = 0x1f,
    HandsetKey = 0x20,
    HandsetLock = 0x21,
    HandsetScreen = 0x22,
    ParamSet = 0x24,
    NvRead = 0x26,
    NvWrite = 0x27,
    Control = 0x29,
    ErrorRead = 0x2a,
    ErrorClear = 0x2b,
    SymbolErrorRateReset = 0x2c,
    SymbolErrorRateReport = 0x2d,
    Test = 0x2e,
    GetDipSwitch = 0x2f,
    SetDipSwitch = 0x30,
    VocoderPCMLoopback = 0x31,
    VocoderPKTLoopback = 0x32,
    CallOriginate = 0x35,
    CallTerminate = 0x36,
    Download = 0x3a,
    TestModeFtm = 0x3b,
    TestState = 0x3d,
    State = 0x3f,
    PilotSets = 0x40,
    Spc = 0x41,
    BadSpcMode = 0x42,
    ParamGet2 = 0x43,
    SerialChange = 0x44,
    Password = 0x46,
    BadSecMode = 0x47,
    PreferredRoamingListWrite = 0x48,
    PreferredRoamingListRead = 0x49,
    SubsysCmd = 0x4b,

    FeatureQuery = 0x51,
    SmsRead = 0x53,
    SmsWrite = 0x54,
    SupFrameErrorRate = 0x55,
    SupWalshCodes = 0x56,
    SetMaxSupChannels = 0x57,
    ParamGetIS95B = 0x58,
    FsOperation = 0x59,
    AkeyVerify = 0x5a,
    HandsetBitmapScreen = 0x5b,
    ConfigComms = 0x5c,
    ExtLogmask = 0x5d,

    EventReport = 0x60,
    StreamingConfig = 0x61,
    ParamRetrieve = 0x62,
    StatusSnapshot = 0x63,
    Rpc = 0x64,
    GetProperty = 0x65,
    PutProperty = 0x66,
    GetGuid = 0x67,
    UserCommand = 0x68,
    GetPermProperty = 0x69,
    PutPermProperty = 0x6a,
    PermUserCommand = 0x6b,
    GpsSessionControl = 0x6c,
    GpsSearchGrid = 0x6d,
    GpsStatistics = 0x6e,
    Route = 0x6f,
    IS2000Status = 0x70,
    RlpStatisticsReset = 0x71,
    TdsoStatisticsReset = 0x72,
    LogConfig = 0x73,
    TraceEventReport = 0x74,
    SbiRead = 0x75,
    SbiWrite = 0x76,
    SsdVerify = 0x77,
    LogOnDemand = 0x78,
    ExtMessage = 0x79,
    Oncrpc = 0x7a,
    ProtocolLoopback = 0x7b,
    ExtBuildId = 0x7c,
    ExtMessageConfig = 0x7d,
    ExtMessageTerse = 0x7e,
    ExtMessageTerseTranslate = 0x7f,
    SubsysCommandVer2 = 0x80,
    EventMaskGet = 0x81,
    EventMaskSet = 0x82,

    ChangePortSettings = 0x8c,
    CountryInfo = 0x8d,
    SupServiceRequest = 0x8e,
    MmsOriginateSmsRequest = 0x8f,
    MeasurementMode = 0x90,
    MeasurementRequest = 0x91,
    QsrExtMessageTerse = 0x92,

    LgfScreenShot = 0x96,

    SmsTest = 0xdc,

    WebdloadCommon = 0xef,
    Mtc = 0xf0,
    WmcsyncMapping = 0xf1,

    UsetDataBackup = 0xf9,
    TestMode = 0xfa,
    UdmSmsMode = 0xfc,
    LcdQTest = 0xfd,
    EriCommand = 0xfe,
}

#[derive(Debug)]
pub struct QmdlExtMessagePacket {
    pub timestamp_type: u8,
    pub num_args: u8,
    pub drop_cnt: u8,
    pub timestamp: DateTime<Utc>,
    pub line_number: u16,
    pub subsys_id: u16,
    pub subsys_mask: u32,

    pub message: String,
    pub file: String,
}
impl QmdlExtMessagePacket {
    pub fn from_data(data: &[u8]) -> Result<Self> {
        if data.len() < 22 {
            bail!("Data too short!");
        }

        let strs: Vec<_> = data[20..].split(|v| *v == 0x00).collect();
        if strs.len() < 2 {
            bail!("Less than two NULL-terminated strings found!");
        }

        let timestamp = u64::from_le_bytes(data[4..12].try_into()?);
        /* Lower 16 bits is a counter since the last 1.25 ms tick, in "1/23 chip units" */
        let ts_us = (timestamp >> 16) * 1250;
        let timestamp = DateTime::from_timestamp_micros(ts_us as i64)
            .ok_or_else(|| anyhow!("Could not convert timestamp"))?
            + TimeDelta::new(315945800, 0).expect("Could not create GPS time delta");

        Ok(Self {
            timestamp_type: data[1],
            num_args: data[2],
            drop_cnt: data[3],
            timestamp,
            line_number: u16::from_le_bytes(data[12..14].try_into()?),
            subsys_id: u16::from_le_bytes(data[14..16].try_into()?),
            subsys_mask: u32::from_le_bytes(data[16..20].try_into()?),
            message: String::from_utf8_lossy(strs[0]).to_string(),
            file: String::from_utf8_lossy(strs[1]).to_string(),
        })
    }
}

pub enum QmdlPacket {
    ExtMessage(QmdlExtMessagePacket),
    Other(QmdlDiagCmdCode),
    Unknown(u8),
}
impl QmdlPacket {
    pub fn from_data(data: &[u8]) -> Result<Self> {
        if data.is_empty() {
            bail!("Data too short!");
        }

        Ok(match QmdlDiagCmdCode::try_from(data[0]) {
            Ok(QmdlDiagCmdCode::ExtMessage) => {
                Self::ExtMessage(QmdlExtMessagePacket::from_data(data)?)
            }
            Ok(code) => Self::Other(code),
            Err(_) => Self::Unknown(data[0]),
        })
    }
}
