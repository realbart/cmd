//! Build-number boundaries, independent of the current clock.

#[path = "../build_version.rs"]
mod build_version;

#[test]
fn build_number_counts_full_hours_and_rejects_overflow() {
    let epoch = 1_798_761_600;
    assert_eq!(build_version::hours(epoch, epoch).unwrap(), 0);
    assert_eq!(build_version::hours(epoch, epoch + 3599).unwrap(), 0);
    assert_eq!(build_version::hours(epoch, epoch + 3600).unwrap(), 1);
    assert_eq!(build_version::hours(epoch, epoch + 65_535 * 3600).unwrap(), 65_535);
    assert!(build_version::hours(epoch, epoch + 65_536 * 3600).unwrap_err().contains("rollover-version.py"));
    assert!(build_version::hours(epoch, epoch - 1).is_err());
}

#[test]
fn epoch_must_be_unambiguous() {
    assert_eq!(build_version::epoch("build-epoch = 123 # UTC\n").unwrap(), 123);
    assert!(build_version::epoch("").is_err());
    assert!(build_version::epoch("build-epoch = 1\nbuild-epoch = 2").is_err());
    assert!(build_version::epoch("build-epoch = bad").is_err());
    assert!(build_version::current("build-epoch = bad").is_err());
}
