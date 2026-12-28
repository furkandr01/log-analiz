use chrono::NaiveDateTime;
use std::collections::{HashMap, VecDeque};
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::net::IpAddr;

#[derive(Debug, PartialEq)]
struct Giris {
    basarili: bool,
    ip: IpAddr,
    kullanici: String,
    zaman: NaiveDateTime,
}

fn ayristir(satir: &str) -> Option<Giris> {
    let parcalar: Vec<&str> = satir.split_whitespace().collect();
    if parcalar.len() != 4 {
        return None;
    }
    let basarili = match parcalar[1] {
        "OK" => true,
        "FAIL" => false,
        _ => return None,
    };
    let ip = parcalar[3].strip_prefix("ip=")?.parse().ok()?;
    let kullanici = parcalar[2].strip_prefix("user=")?.to_string();
    let zaman = NaiveDateTime::parse_from_str(parcalar[0], "%Y-%m-%dT%H:%M:%S").ok()?;
    Some(Giris {
        basarili,
        ip,
        kullanici,
        zaman,
    })
}

#[derive(Default)]
struct Ozet {
    hata: u32,
    hatadan_sonra_giris: bool,
    son_denemeler: VecDeque<NaiveDateTime>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let arg: Vec<String> = env::args().collect();
    if arg.len() < 2 {
        return Err("Kullanım: program <dosya_yolu> [esik]".into());
    }
    let dosya = File::open(&arg[1])?;
    let esik: u32 = match arg.get(2) {
        Some(s) => s.trim().parse()?, // s metnini sayıya çevirin
        None => 3,
    };
    let mut ipler: HashMap<IpAddr, Ozet> = HashMap::new();
    let mut bozuk = 0;
    let mut kullanicilar: HashMap<String, u32> = HashMap::new();
    for satir in BufReader::new(dosya).lines() {
        match ayristir(&satir?) {
            Some(giris) => {
                let ozet = ipler.entry(giris.ip).or_default();
                if !giris.basarili {
                    ozet.son_denemeler.push_back(giris.zaman);
                    while (giris.zaman - ozet.son_denemeler[0]).num_seconds() > 60 {
                        ozet.son_denemeler.pop_front();
                    }
                    ozet.hata = ozet.hata.max(ozet.son_denemeler.len() as u32);
                    *kullanicilar.entry(giris.kullanici).or_default() += 1;
                } else if ozet.hata >= esik {
                    ozet.hatadan_sonra_giris = true;
                }
            }
            None => bozuk += 1,
        }
    }
    let mut supheli: Vec<_> = ipler.iter().filter(|(_, o)| o.hata >= esik).collect();
    supheli.sort_by(|a, b| b.1.hata.cmp(&a.1.hata).then(a.0.cmp(b.0)));
    for (ip, o) in supheli {
        let uyari = if o.hatadan_sonra_giris {
            "  <-- SONRA GİRİŞ YAPTI"
        } else {
            ""
        };
        println!("{ip:<16} 1 dk içinde en çok {} başarısız{uyari}", o.hata);
    }
    println!("Okunamayan satır: {bozuk}");
    let mut sirali: Vec<_> = kullanicilar.iter().collect();
    sirali.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("En çok denenen kullanıcılar:");
    for (ad, sayi) in sirali.iter().take(3) {
        println!("{ad:<16} {sayi}");
    }
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gecerli_satir_okunur() {
        let g = ayristir("2026-12-28T09:00:01 FAIL user=a ip=192.0.2.1").unwrap();
        assert!(!g.basarili);
        assert_eq!(g.ip.to_string(), "192.0.2.1");
    }

    #[test]
    fn bozuk_satir_reddedilir() {
        assert_eq!(ayristir("bu satir bozuk"), None);
    }

    #[test]
    fn gecersiz_ip_reddedilir() {
        let satir = "2026-12-28T09:00:01 FAIL user=a ip=abc";
        assert_eq!(ayristir(satir), None);
    }
}
