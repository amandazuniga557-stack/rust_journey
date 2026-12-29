use std::io::{self, Write};

fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

struct Lead {
    name: String,
    contact: String,
    offer: String,
    followed_up: bool,
}

fn main () {
    //2. Create your first lead instance
    let first_lead = Lead {
        name: String::from("Ayleen Zuniga"),
        contact: String::from("+504 9999-0000"),
        offer: String::from("WhatsApp Booking Bot"),
        followed_up: false,
    }; // this hoe closes the loop

    let second_lead = Lead {
        name: String::from("Nicolle Calix"),
        contact: String::from("+504 8888-1111"),
        offer: String::from("WhatsApp Booking Bot"),
        followed_up: false,
    }; // this hoes closes dis loop   

    let mut pipeline: Vec<Lead> = Vec::new();
    pipeline.push(first_lead);
    pipeline.push(second_lead);

    let new_name = read_line("New lead name: ");
    let new_contact = read_line("New lead contact: ");
    let new_offer = read_line("Offer: ");

    let third_lead= Lead {
        name: new_name,
        contact: new_contact,
        offer: new_offer,
        followed_up: false,

    };
    pipeline.push(third_lead);   

    // 3. Print the lead details using dot notation
    println!("--- Outreach Pipeline ---");
    for lead in &pipeline {
        println!(
            "Lead: {} | Contact: {} | Offer: {} | followed_up:{}",
            lead.name,
            lead.contact,
            lead.offer,
            lead.followed_up
        );
    } //dis hoe closes all loops ong
} // dis hoe close fn main bichh
    

