use crate::os::Env;

pub fn init() -> Result<Env, Box<dyn std::error::Error>> {
    let env = Env::detect()?;
    println!("OS: {}", env.os_type);
    println!("Arch: {}", env.architecture);
    println!("Project root: {}", env.project_root_dir);
    Ok(env)
}
