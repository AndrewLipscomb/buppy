use peg_parser::variables::parse_input::{ParsedResources, parse_input};

fn main() {
    let input = r#"
        $user = "bruce"

        file { $name:
          ensure => "file",
          owner  => $user,
          group  => {
            "hello" => "doggy name is ${user}",
            chansey => 6
            },
          mode   => $mode,
        }
    "#;

    let parsed = match parse_input(input) {
        Ok(val) => val,
        Err(e) => {
            eprintln!("Failed to parse input - {:#?}", e);
            return;
        }
    };

    let ParsedResources {
        resources,
        variables,
    } = parsed;

    for resource in resources {
        let apply_result = resource.enact(&variables);
        match apply_result {
            Ok(changed) => {
                if changed {
                    println!("Resource changed");
                } else {
                    println!("Resource unchanged")
                }
            }
            Err(e) => {
                eprintln!("Failed to apply resource - {}", e);
            }
        }
    }
}
