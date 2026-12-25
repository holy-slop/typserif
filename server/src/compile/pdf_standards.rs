use chrono::{Datelike, Timelike};
use typst::foundations::Datetime;
use typst_pdf::{PdfFormatOptions, PdfOptions, PdfStandard, PdfStandards, Timestamp};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PdfVariant {
    Plain,
    Archive,
    Accessible,
}

impl PdfVariant {
    pub fn from_format(format: &str) -> Option<Self> {
        match format {
            "pdf" => Some(Self::Plain),
            "pdf-a" => Some(Self::Archive),
            "pdf-ua" => Some(Self::Accessible),
            _ => None,
        }
    }

    fn standard(self) -> Option<PdfStandard> {
        match self {
            Self::Plain => None,
            Self::Archive => Some(PdfStandard::A_2b),
            Self::Accessible => Some(PdfStandard::UA_1),
        }
    }

    pub fn options(self) -> PdfOptions {
        let Some(standard) = self.standard() else {
            return PdfOptions::default();
        };
        let standards = PdfStandards::new([standard]).expect("one standard never conflicts with itself");
        PdfOptions {
            timestamp: current_timestamp(),
            format: PdfFormatOptions { standard: Some(standards), ..Default::default() },
            ..Default::default()
        }
    }
}

fn current_timestamp() -> Option<Timestamp> {
    let now = chrono::Utc::now();
    let datetime = Datetime::from_ymd_hms(
        now.year(),
        now.month() as u8,
        now.day() as u8,
        now.hour() as u8,
        now.minute() as u8,
        now.second() as u8,
    )?;
    Some(Timestamp::new_utc(datetime))
}

#[cfg(test)]
mod tests {
    use super::PdfVariant;

    #[test]
    fn only_pdf_formats_have_a_variant() {
        assert_eq!(PdfVariant::from_format("pdf"), Some(PdfVariant::Plain));
        assert_eq!(PdfVariant::from_format("pdf-a"), Some(PdfVariant::Archive));
        assert_eq!(PdfVariant::from_format("pdf-ua"), Some(PdfVariant::Accessible));
        assert_eq!(PdfVariant::from_format("png"), None);
    }

    #[test]
    fn standards_set_a_date_and_plain_files_do_not() {
        assert!(PdfVariant::Plain.options().timestamp.is_none());
        assert!(PdfVariant::Archive.options().timestamp.is_some());
        assert!(PdfVariant::Accessible.options().format.standard.is_some());
    }
}
