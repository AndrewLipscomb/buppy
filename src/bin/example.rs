use peg_parser::variables::parse_input::{ParsedResources, parse_input};

fn main() {
    let input = r#"
        $user = "andrew"
        $mode = "0664"
        $name = "test_file"

        file { "/tmp/${name}":
          ensure => "present",
          owner  => $user,
          group  => "andrew",
          mode   => $mode,
          content => 'wiggle wiggle woo',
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
