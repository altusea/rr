use jiff::{Timestamp, Unit, ZonedDateTime, civil::date, fmt::strtime, tz::TimeZone};

fn main() {
    // 时间戳（UTC）
    let ts = Timestamp::now();
    println!("{ts}");

    // 按时区展示同一时刻
    let tz = TimeZone::get("Asia/Shanghai").unwrap();
    let zdt: ZonedDateTime = ts.to_zoned_datetime(tz);
    println!("{zdt}");

    // 解析/格式化
    let parsed: ZonedDateTime = "2024-06-22T16:22:25+08:00[Asia/Shanghai]".parse().unwrap();
    println!("{}", strtime::format("%Y/%m/%d %H:%M", &parsed).unwrap());

    // 民用日期运算（无时区，不会出现夏令时歧义）
    let d = date(2024, 2, 28);
    println!("{} + 1 day = {}", d, d.tomorrow().unwrap());
    println!(
        "{} + 1 month = {}",
        d,
        d.checked_add(jiff::Span::new().months(1)).unwrap()
    );

    // 两个时刻之间的跨度
    let span = ts.since(parsed.timestamp()).unwrap();
    let days = span
        .total(jiff::SpanTotal::from(Unit::Day).days_are_24_hours())
        .unwrap();
    println!("距今 {} 天", days.round() as i64);

    // 四舍五入到整点
    println!("{}", ts.round(Unit::Hour).unwrap());
}
