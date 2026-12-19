use colored::*;

pub fn print_help() {
    println!("\n{}", "Apps & System:".bold().underline());
    println!(
        "  {}          Install an app or local .deb file",
        "install app <name>".cyan()
    );
    println!(
        "  {}             Install recommended GPU & Wi-Fi drivers",
        "install drivers".cyan()
    );
    println!(
        "  {}           Completely remove an app including leftovers",
        "remove app <name>".cyan()
    );
    println!(
        "  {}               Fully update system & apps",
        "update system".cyan()
    );
    println!(
        "  {}               Guided step-by-step system repair",
        "repair system".cyan()
    );
    println!(
        "  {}                Clean up package cache, logs & trash",
        "clean system".cyan()
    );
    println!(
        "  {}                    Show and close top 3 RAM-consuming apps\n",
        "memwaste".cyan()
    );

    println!("{}", "Quick Help & Resets:".bold().underline());
    println!(
        "  {}                 Restart sound and Bluetooth audio",
        "reset audio".cyan()
    );
    println!(
        "  {}               Restart Wi-Fi and network manager",
        "reset network".cyan()
    );
    println!("  {}                   Flush DNS cache", "reset dns".cyan());
    println!(
        "  {}                    Fix dual-boot time (Windows/Linux)",
        "fix time".cyan()
    );
    println!(
        "  {}                   Show current Wi-Fi network & password",
        "show wifi".cyan()
    );
    println!(
        "  {}                     Show local & public IP address",
        "show ip".cyan()
    );
    println!(
        "  {}                     Show recent commands & repeat by number\n",
        "history".cyan()
    );

    println!("{}", "Diagnostics & Drives:".bold().underline());
    println!(
        "  {}                  Check disk space and largest folders",
        "check disk".cyan()
    );
    println!(
        "  {}                List all connected drives",
        "check drives".cyan()
    );
    println!(
        "  {}          Inspect a single drive in detail",
        "check drive <name>".cyan()
    );
    println!(
        "  {}              Check CPU, GPU, RAM and temperatures",
        "check hardware".cyan()
    );
    println!(
        "  {}                Show system errors since boot",
        "check errors".cyan()
    );
    println!(
        "  {}               Find frozen or blocking apps",
        "check blocked".cyan()
    );
    println!(
        "  {}               Show rarely used applications",
        "show appwaste".cyan()
    );
    println!(
        "  {}               Check battery level, remaining runtime & health",
        "check battery".cyan()
    );
    println!(
        "  {}          Safely mount a drive",
        "mount drive <name>".cyan()
    );
    println!(
        "  {}        Safely unmount a drive (incl. blocker check)",
        "unmount drive <name>".cyan()
    );
    println!(
        "  {}            Repair write permissions on a drive",
        "fix drive <name>".cyan()
    );
    println!(
        "  {}         Unlock Windows lock (Fast Startup) on NTFS\n",
        "unlock drive <name>".cyan()
    );

    println!("{}", "Files & Permissions:".bold().underline());
    println!(
        "  {}               Clearly list folders and files",
        "list [folder]".cyan()
    );
    println!(
        "  {}            Search for a file in your home directory (~/)",
        "find file <name>".cyan()
    );
    println!(
        "  {}              Extract archive (.zip, .tar.gz, .7z, .rar)",
        "extract <file>".cyan()
    );
    println!(
        "  {}                 Display a text file page by page",
        "more <file>".cyan()
    );
    println!(
        "  {}  Grant a Flatpak app access to a drive\n",
        "allow app <app> drive <nr>".cyan()
    );
}
