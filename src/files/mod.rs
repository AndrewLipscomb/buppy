file { "my_file":
    ensure: true,
    because => {
        dingle => "tine"
    }
}