// // lib is called njtree
// pub fn add(left: u64, right: u64) -> u64 {
//     left + right
// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn it_works() {
//         let result = add(2, 2);
//         assert_eq!(result, 4);
//     }
// }

use std::{fmt::{Display, write}, fs::read_to_string};
// automatically implements debug for SeqRecord
// impl is custom record of what you want for debugging, right now same as display for printing
#[derive(Debug)]
pub struct SeqRecord {
    //a struct is to "keep shit together"
    // Two lists, one sequences and one names
    pub name:String,
    // string is not the same as a python string
    // sequence:Vec<char>,
    pub sequence:String,
    // sequence is a vector, "a list of shit"
    // python abstracts the messiness of strings
    // char is a character "...which you don't want to investigate because it will drive you crazy"
    // for our cases all chars will be 8 bytes
// most important thing, neither one has a size, not very efficient struct but nws

}

// NOTES
// cargo check vs cargo clippy
// cargo clippy pedantic
// result of read is an enum, T, E types
// T and E depend on result, two types of whatever
// result will be either Ok or Err
// either T or E, rust infers type(?)

fn calc_distance(sr1:&SeqRecord, sr2:&SeqRecord) -> Result<u64, String> {
    // todo()
    if sr1.sequence.len() != sr2.sequence.len() {
        return Err("Length of sequences not equals".to_string());
    }
    let mut distance = 0;
    // take two sequence record fields
    // sr1.sequence.chars().for_each(f);
    let seq1: Vec<char> = sr1.sequence.chars().collect();
    let seq2: Vec<char> = sr2.sequence.chars().collect();
    for i in 0..sr1.sequence.len() { 
        // todo!()
        if seq1[i] != seq2[i]{
            distance+=1;
        }
    }
    // char is iterator. iterator does no exist yet but i
    // ..= includes last one
    Ok(distance)

    
}
// pub type DistanceMatrix = Vec<Vec<u64>>;
pub struct DistanceMatrix {
    dm:Vec<Vec<u64>>,

}
impl Display for DistanceMatrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let dist_mat_string = {
            let mut rows: String = String::new();

            for v in &self.dm {
                let mut row: String = String::new();
                for d in v {
                    row.push_str(&format!("{d:_^5} "));
                    }   
                rows.push_str(&row);
                rows.push('\n');
            
            }
        rows
        };
    write!(f, "{dist_mat_string}") // f is where it will write, in quotes is what we want to write
    }
}

pub fn prepare_dist_matrix(sequences_input: &[SeqRecord]) -> Result<DistanceMatrix, String> {
    // &str is string slice, not String
    // if we have error checking in result, we need 
    let mut dm: DistanceMatrix = DistanceMatrix {dm: (Vec::new())};
    let sr_count = sequences_input.len();
    for i in 0..sr_count{
        let mut distances_temp:Vec<u64> = Vec::new();
        for j in 0..sr_count{
            let d_result = calc_distance(&sequences_input[i],&sequences_input[j])?;
            // ? if function returns an error, it will pass error to this function. if no error then returns value
            distances_temp.push(d_result);
        }
        dm.dm.push(distances_temp);
    }
    // todo!();
    Ok(dm)
}

pub fn read_fasta(path:String) -> Option<Vec<SeqRecord>> {
    // option meaning it's optional to return this, either None or Some
    let file_result = read_to_string(path);
    // if file_result.is_ok() {
    // if let Ok(fasta_string) = file_result{
    //     // let fasta_string:String = file_result.unwrap();
    //     // avoid using unwrap on things... now ok
    //     // will never fail since result is okay within if statement
    // } else { 
    //     // if result is not okay
    //     println!("file read error")
    
    // functions with bool start with "is" largely
    // file_result

// THE BEST WAY TO DO IT WITH AN ENUM, exhaustive list
// quick fix > match arms
    match file_result{
        Ok(fasta_string) => {
            let mut seq_recs: Vec<SeqRecord> = Vec::new();
            // same as vec![]
            // let seqs: Vec<SeqRecord> = vec![];
            let fasta_lines:Vec<_> = fasta_string.lines().collect();
            // lines is an iterator, it's not an object, it doesn't exist
            // whenever you see iterator, this thing is not a thing, it's a potential list of strings
            // when you add .collect() this makes it into something
            // &str is NOT a string "but we can't get into it... because that is a DEEP HOLE" -kr
            // we now have a vector of lines/seqs
            let mut name:String = String::new();

            let mut sequence:String = String::new();

            for fasta_line in fasta_lines {

                if fasta_line.starts_with('>') {
                    if !name.is_empty() && !sequence.is_empty(){
                        let seq_rec = SeqRecord{name: name.clone(), sequence: sequence.clone()};
                        seq_recs.push(seq_rec);
                        sequence = String::new();
                    }
                    name = fasta_line.strip_prefix('>').unwrap_or_default().to_string();
                    // unwrap or defaulteither return the thing or if it fails it will return default, empty string
                } else {
                    // todo()
                    sequence.push_str(fasta_line);
                    // pushing to sequence, manipulating it

                }
            
            }
            if !name.is_empty() && !sequence.is_empty(){
                let seq_rec = SeqRecord{name: name.clone(), sequence: sequence.clone()};
                seq_recs.push(seq_rec);
            }
            // 
            Some(seq_recs)
        },
        Err(e) => {
            println!("{e}");
        None}
}
}


