#[derive(Debug)]
enum UsState {
    Alabama,
    // Alaska,
    // Arizona,
    // Arkansas,
    // California,
    // Colorado,
    // Connecticut,
    // Delaware,
    // Florida,
    // Georgia,
    // Hawaii,
    // Idaho,
    // Illinois,
    // Indiana,
    // Iowa,
    // Kansas,
    // Kentucky,
    // Louisiana,
    // Maine,
    // Maryland,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

impl UsState {
    fn established_in(&self, year: i32) -> bool {
        match self {
            UsState::Alabama => year > 1820,
            _ => false,
        }
    }
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("lucky penny");
            1
        }
        Coin::Nickel => {
            println!("lucky nickel");
            5
        }
        Coin::Dime => {
            println!("lucky dime");
            10
        }
        Coin::Quarter(state) => {
            println!("lucky quarter from {:?}", state);
            25
        }
    }
}

fn describe_state_quarter(coin: Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.established_in(1990) {
            Some(format!("State quarter from {:?}", state))
        } else {
            Some(format!("State quarter from {:?}", state))
        }
    } else {
        None
    }
}

fn describe_state_quarter_2(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };
    if state.established_in(1990) {
        Some(format!("State quarter from {:?}", state))
    } else {
        Some(format!("State quarter from {:?}", state))
    }
}

fn describe_state_quarter_3(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };
    if state.established_in(1990) {
        Some(format!("State quarter from {:?}", state))
    } else {
        Some(format!("State quarter from {:?}", state))
    }
}

fn main() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("{:?} {:?} {:?}", five, six, none);

    //if let and match comp
    let config_max = Some(3u8);
    match config_max {
        Some(max) => println!("the maximum value is {max}"),
        _ => (),
    }
    if let Some(max) = config_max {
        println!("the maximum value is {max}");
    }

    let mut count = 0;
    let coin = Coin::Quarter(UsState::Alabama); // Create a coin to use in the example

    if let Coin::Quarter(state) = coin {
        println!("State quarter from {:?}", state);
    } else {
        count += 1;
    }

    // Test the functions
    let test_coin = Coin::Quarter(UsState::Alabama);
    println!("Value: {} cents", value_in_cents(test_coin));

    let test_coin2 = Coin::Quarter(UsState::Alabama);
    if let Some(description) = describe_state_quarter(test_coin2) {
        println!("{}", description);
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
