// // calling njtree from lib, since we set it up earlier
// use njtree::add;
use njtree::{read_fasta, prepare_dist_matrix, DistanceMatrix};
fn main() -> Result<(), String> {
    // let seq_recs_opt = read_fasta("tests/data/testsmall.fasta".to_string());
    let seq_recs_opt = read_fasta("tests/data/test.fasta".to_string());

    if let Some(sr) = seq_recs_opt {
        let dm: DistanceMatrix = prepare_dist_matrix(&sr)?;
        println!("{dm}"); // print vector of vectors by ?, called a format specifier

    }
        // vector can always be coerced to a slice
        // prints a debug version
        // println!("{sr:?}");
        // let sr1 = &sr[0];
        // let sr2 = &sr[3];
        // // always use addresses (&) if possible, don't make unnecessary copies
        // let d_result = calc_distance(sr1, sr2)?;
        // if let Ok(d) = d_result { println!("{d}") };
        // match d_result{
        //     Ok(d) => println!("{d}"),
        //     Err(_) => (),
        // }
        Ok(())
    }

// }

