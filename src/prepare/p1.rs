use super::archive::{archive, member};
use super::split::Split;
use super::table::{Kind, Table};
use crate::Receipt;
use anyhow::{Context, Result, bail, ensure};
use calamine::{DataType, Reader as ExcelReader, Xls};
use csv::{Reader, ReaderBuilder, StringRecord};
use flate2::read::GzDecoder;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufReader, Cursor, Read};

type Data = Result<(Table, Split)>;
const MIB: u64 = 1024 * 1024;

pub(super) fn load(receipt: &Receipt) -> Data {
    let file = File::open(&receipt.files[0].path)?;
    match receipt.id.as_str() {
        "cancer" => {
            let mut zip = archive(file)?;
            cancer(member(&mut zip, "wdbc.data", MIB)?)
        }
        "housing" => housing(file),
        "concrete" => {
            let mut zip = archive(file)?;
            concrete(member(&mut zip, "Concrete_Data.xls", MIB)?)
        }
        "bank" => {
            let mut outer = archive(file)?;
            let mut inner = Vec::new();
            member(&mut outer, "bank.zip", MIB)?.read_to_end(&mut inner)?;
            let mut zip = archive(Cursor::new(inner))?;
            bank(member(&mut zip, "bank-full.csv", 8 * MIB)?)
        }
        "cover" => {
            let mut zip = archive(file)?;
            let gz = member(&mut zip, "covtype.data.gz", 12 * MIB)?;
            cover(GzDecoder::new(gz).take(96 * MIB))
        }
        "fraud" => {
            let mut zip = archive(file)?;
            fraud(member(&mut zip, "creditcard.csv", 160 * MIB)?)
        }
        "fashion" => fashion(receipt),
        "movies" => movies(file),
        "bike" => {
            let mut zip = archive(file)?;
            bike(member(&mut zip, "hour.csv", 2 * MIB)?)
        }
        _ => bail!("no native P1 preparation for {}", receipt.id),
    }
}

fn expect_header(reader: &mut Reader<impl Read>, expected: &str) -> Result<()> {
    ensure!(
        reader.headers()?.iter().eq(expected.split(',')),
        "unexpected source columns"
    );
    Ok(())
}

fn cancer(input: impl Read) -> Data {
    let mut names = Vec::new();
    let measures = [
        "radius",
        "texture",
        "perimeter",
        "area",
        "smoothness",
        "compactness",
        "concavity",
        "concave points",
        "symmetry",
        "fractal dimension",
    ];
    for group in ["mean", "error", "worst"] {
        names.extend(measures.iter().map(|m| {
            if group == "error" {
                format!("{m} error")
            } else {
                format!("{group} {m}")
            }
        }));
    }
    names.push("target".into());
    let mut t = Table::new(names, Kind::Float, true, "malignant = 1")?;
    t.fields[30].kind = Kind::Integer;
    let mut ids = HashSet::new();
    let mut reader = ReaderBuilder::new().has_headers(false).from_reader(input);
    for row in reader.records() {
        let row = row?;
        ensure!(
            row.len() == 32 && ids.insert(row[0].parse::<u64>()?),
            "unexpected WDBC row or duplicate case"
        );
        let diagnosis = match &row[1] {
            "M" => "1",
            "B" => "0",
            _ => bail!("unrecognised diagnosis"),
        };
        let mut features: StringRecord = row.iter().skip(2).collect();
        features.push_field(diagnosis);
        t.push(&features)?;
    }
    let split = t.stratify()?;
    Ok((t, split))
}

fn housing(input: impl Read) -> Data {
    let mut reader = Reader::from_reader(input);
    expect_header(
        &mut reader,
        "longitude,latitude,housing_median_age,total_rooms,total_bedrooms,population,households,median_income,median_house_value,ocean_proximity",
    )?;
    let mut t = Table::new(
        reader.headers()?.iter().map(|s| {
            if s == "median_house_value" {
                "target"
            } else {
                s
            }
        }),
        Kind::Float,
        false,
        "USD",
    )?;
    t.fields[9].kind = Kind::Category;
    for row in reader.records() {
        t.push(&row?)?;
    }
    ensure!(
        t.fields[4].missing == 207,
        "unexpected missing bedroom count"
    );
    let split = Split::random(t.len())?;
    Ok((t, split))
}

fn concrete(mut input: impl Read) -> Data {
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes)?;
    let mut workbook = Xls::new(Cursor::new(bytes))?;
    let sheet = workbook.worksheet_range_at(0).context("empty workbook")??;
    ensure!(
        sheet.width() == 9 && sheet.height() == 1031,
        "unexpected concrete worksheet dimensions"
    );
    let mut t = Table::new(
        [
            "cement",
            "slag",
            "ash",
            "water",
            "plasticiser",
            "coarse",
            "fine",
            "age",
            "target",
        ],
        Kind::Float,
        false,
        "MPa",
    )?;
    for row in sheet.rows().skip(1) {
        let mut values = StringRecord::new();
        for value in row {
            values.push_field(
                &value
                    .as_f64()
                    .context("non-numeric concrete cell")?
                    .to_string(),
            );
        }
        t.push(&values)?;
    }
    let split = Split::random(t.len())?;
    Ok((t, split))
}

fn bank(input: impl Read) -> Data {
    let mut reader = ReaderBuilder::new().delimiter(b';').from_reader(input);
    expect_header(
        &mut reader,
        "age,job,marital,education,default,balance,housing,loan,contact,day,month,duration,campaign,pdays,previous,poutcome,y",
    )?;
    let header = reader
        .headers()?
        .iter()
        .filter(|s| *s != "duration" && *s != "y")
        .chain(["target"]);
    let mut t = Table::new(header, Kind::Integer, true, "subscription = 1")?;
    for field in &mut t.fields {
        if matches!(
            field.name.as_str(),
            "job"
                | "marital"
                | "education"
                | "default"
                | "housing"
                | "loan"
                | "contact"
                | "month"
                | "poutcome"
        ) {
            field.kind = Kind::Category;
        }
    }
    for row in reader.records() {
        let row = row?;
        let mut cols: StringRecord = row
            .iter()
            .take(11)
            .chain(row.iter().skip(12).take(4))
            .collect();
        cols.push_field(match &row[16] {
            "yes" => "1",
            "no" => "0",
            _ => bail!("unknown subscription label"),
        });
        t.push(&cols)?;
    }
    let split = t.stratify()?;
    Ok((t, split))
}

fn cover(input: impl Read) -> Data {
    let mut reader = ReaderBuilder::new().has_headers(false).from_reader(input);
    let header = (0..54)
        .map(|i| format!("x{i}"))
        .chain(["target".to_string()]);
    let mut t = Table::with_capacity(header, Kind::Integer, true, "cover type (1–7)", 80 << 20)?;
    let mut row = StringRecord::new();
    while reader.read_record(&mut row)? {
        ensure!(
            row.len() == 55 && (1..=7).contains(&row[54].parse::<u8>()?),
            "invalid cover record"
        );
        for (start, width) in [(10, 4), (14, 40)] {
            let mut ones = 0;
            for cell in row.iter().skip(start).take(width) {
                match cell {
                    "1" => ones += 1,
                    "0" => {}
                    _ => bail!("invalid cover indicator"),
                }
            }
            ensure!(ones == 1, "invalid cover one-hot group");
        }
        t.push(&row)?;
    }
    let split = t.stratify()?;
    Ok((t, split))
}

fn fraud(input: impl Read) -> Data {
    let mut reader = Reader::from_reader(input);
    let names: Vec<_> = (1..=28).map(|i| format!("V{i}")).collect();
    let mut header = vec!["Time"];
    header.extend(names.iter().map(String::as_str));
    header.extend(["Amount", "Class"]);
    expect_header(&mut reader, &header.join(","))?;
    header[30] = "target";
    let mut t = Table::with_capacity(header, Kind::Float, true, "fraud = 1", 145 << 20)?;
    t.fields[30].kind = Kind::Integer;
    let mut times = Vec::new();
    let mut row = StringRecord::new();
    while reader.read_record(&mut row)? {
        let stamp = row[0].parse::<f64>()?;
        ensure!(
            stamp.fract() == 0. && stamp >= 0. && matches!(&row[30], "0" | "1"),
            "invalid fraud time or label"
        );
        times.push(stamp as u64);
        t.push(&row)?;
    }
    let split = Split::chronological(&times)?;
    let window = |indices: &[usize]| {
        format!(
            "{}–{} s",
            times[indices[0]],
            times[*indices.last().unwrap()]
        )
    };
    t.windows = Some([window(&split.train), window(&split.test)]);
    Ok((t, split))
}

fn idx_stream(receipt: &Receipt, name: &str, header: &[u32]) -> Result<BufReader<GzDecoder<File>>> {
    let path = &receipt
        .files
        .iter()
        .find(|f| f.path.ends_with(name))
        .context("missing IDX file")?
        .path;
    let mut stream = BufReader::new(GzDecoder::new(File::open(path)?));
    for &value in header {
        let mut field = [0; 4];
        stream.read_exact(&mut field)?;
        ensure!(
            u32::from_be_bytes(field) == value,
            "unexpected IDX header in {name}"
        );
    }
    Ok(stream)
}

fn fashion(receipt: &Receipt) -> Data {
    let header = (0..784)
        .map(|i| format!("p{i}"))
        .chain(["target".to_string()]);
    let mut t = Table::with_capacity(
        header,
        Kind::Integer,
        true,
        "clothing category (0–9)",
        150 << 20,
    )?;
    let encoding: Vec<_> = (0..=255).map(|i| i.to_string()).collect();
    let mut row = StringRecord::new();
    for (part, n) in [("train", 60_000), ("t10k", 10_000)] {
        let mut images = idx_stream(
            receipt,
            &format!("{part}-images-idx3-ubyte.gz"),
            &[2051, n, 28, 28],
        )?;
        let mut labels = idx_stream(receipt, &format!("{part}-labels-idx1-ubyte.gz"), &[2049, n])?;
        let mut pixels = [0; 784];
        let mut label = [0];
        for _ in 0..n {
            images.read_exact(&mut pixels)?;
            labels.read_exact(&mut label)?;
            ensure!(label[0] < 10, "invalid clothing class");
            row.clear();
            for &value in pixels.iter().chain(&label) {
                row.push_field(&encoding[value as usize]);
            }
            t.push(&row)?;
        }
        ensure!(
            images.read(&mut label)? == 0 && labels.read(&mut label)? == 0,
            "extra IDX data"
        );
    }
    let split = Split::official(
        t.len(),
        60_000,
        "official train / t10k (source ordinals concatenated)",
    )?;
    Ok((t, split))
}

fn movies(file: File) -> Data {
    let mut zip = archive(file)?;
    let mut t = Table::new(
        ["user", "item", "target"],
        Kind::Integer,
        true,
        "rating (1–5)",
    )?;
    let mut pairs = HashSet::new();
    for (name, n) in [("ml-100k/u1.base", 80_000), ("ml-100k/u1.test", 20_000)] {
        let input = member(&mut zip, name, 2 * MIB)?;
        let mut reader = ReaderBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .from_reader(input);
        let start = t.len();
        for row in reader.records() {
            let row = row?;
            ensure!(
                row.len() == 4 && (1..=5).contains(&row[2].parse::<u8>()?),
                "invalid rating"
            );
            let key = (row[0].parse::<u16>()?, row[1].parse::<u16>()?);
            ensure!(
                pairs.insert(key),
                "repeated user–movie pair within or across partitions"
            );
            t.push(&row.iter().take(3).collect())?;
        }
        ensure!(t.len() == start + n, "incorrect size for {name}");
    }
    let split = Split::official(
        t.len(),
        80_000,
        "official u1.base / u1.test (source ordinals concatenated)",
    )?;
    Ok((t, split))
}

fn bike(input: impl Read) -> Data {
    let mut reader = Reader::from_reader(input);
    expect_header(
        &mut reader,
        "instant,dteday,season,yr,mnth,hr,holiday,weekday,workingday,weathersit,temp,atemp,hum,windspeed,casual,registered,cnt",
    )?;
    let mut t = Table::new(
        [
            "season",
            "yr",
            "mnth",
            "hr",
            "holiday",
            "weekday",
            "workingday",
            "target",
        ],
        Kind::Integer,
        false,
        "rentals per hour",
    )?;
    let mut times = Vec::new();
    let mut hours = Vec::new();
    for row in reader.records() {
        let row = row?;
        let id = row[0].parse::<u64>()?;
        ensure!(
            id == t.len() as u64 + 1,
            "missing or unordered bike instant"
        );
        ensure!(
            row[14].parse::<u64>()?.checked_add(row[15].parse()?) == Some(row[16].parse()?),
            "inconsistent bike total"
        );
        times.push(id);
        hours.push(format!("{} {:02}:00", &row[1], row[5].parse::<u8>()?));
        t.push(&row.iter().skip(2).take(7).chain([&row[16]]).collect())?;
    }
    let split = Split::chronological(&times)?;
    let window = |indices: &[usize]| {
        format!(
            "{} – {}",
            hours[indices[0]],
            hours[*indices.last().unwrap()]
        )
    };
    t.windows = Some([window(&split.train), window(&split.test)]);
    Ok((t, split))
}
