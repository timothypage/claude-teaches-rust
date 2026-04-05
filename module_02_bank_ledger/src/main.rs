struct Account {
    name: String,
    balance: f64,
}

struct Bank {
    accounts: Vec<Account>,
}

fn main() {
    let mut bank = Bank {
        accounts: Vec::new(),
    };

    let alices_acct = Account {
        name: String::from("alice"),
        balance: 100.0,
    };

    let bobs_acct = Account {
        name: String::from("bob"),
        balance: 80.0,
    };

    bank.accounts.push(alices_acct);
    bank.accounts.push(bobs_acct);

    transfer(&mut bank, "alice", "bob", 30.0);

    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[0].name, bank.accounts[0].balance
    );
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[1].name, bank.accounts[1].balance
    );

    transfer(&mut bank, "alice", "bob", 30.0);
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[0].name, bank.accounts[0].balance
    );
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[1].name, bank.accounts[1].balance
    );

    transfer(&mut bank, "alice", "bob", 30.0);
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[0].name, bank.accounts[0].balance
    );
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[1].name, bank.accounts[1].balance
    );

    transfer(&mut bank, "alice", "bob", 30.0);
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[0].name, bank.accounts[0].balance
    );
    println!(
        "Acct: {} Balance: {:.2}",
        bank.accounts[1].name, bank.accounts[1].balance
    );

}

fn transfer(bank: &mut Bank, from: &str, to: &str, amount: f64) {
    let from_acct_pos = match bank.accounts.iter().position(|a| a.name == from) {
        Some(val) => val,
        None => {
            println!("No from acct found");
            return;
        }
    };

    let to_acct_pos = match bank.accounts.iter().position(|a| a.name == to) {
        Some(val) => val,
        None => {
            println!("No to acct found");
            return;
        }
    };

    if bank.accounts[from_acct_pos].balance < amount {
        println!("Insufficient balance");
        return;
    }

    bank.accounts[from_acct_pos].balance -= amount;
    bank.accounts[to_acct_pos].balance += amount;

    // let from_acct = &bank.accounts[from_acct_pos];
    // let to_acct = &bank.accounts[to_acct_pos];

    // println!("Starting From Acct {} Balance: {:.2}", from_acct.name, from_acct.balance);
    // println!("Starting To Acct {} Balance {:.2}", to_acct.name, to_acct.balance);

    // let from_balance = &mut from_acct.balance;
    // let to_balance = &mut to_acct.balance;

    // *from_balance -= amount;
    // *to_balance += amount;

    // println!("Ending From Acct {} Balance: {:.2}", from_acct.name, from_acct.balance);
    // println!("Ending To Acct {} Balance {:.2}", to_acct.name, to_acct.balance);
}
