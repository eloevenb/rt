use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct CliArgs {
    /// Path to the OBJ file to render
    #[arg(short, long)]
    pub obj_path: Option<String>,

    /// Output image width in pixels
    #[arg(short, long, default_value_t = 600)]
    pub width: usize,

    /// Output image height in pixels
    #[arg(short, long, default_value_t = 400)]
    pub height: usize,

    // Defaults to true
    #[arg(long, default_value_t = true)]
    pub multi_threading: bool,

    /// Number of CPU threads to use (default: all available), ignored if multi_threading is false
    #[arg(short, long)]
    pub threads: Option<usize>,

    /// Enable progress bar
    #[arg(short, long, default_value_t = true)]
    pub progress: bool,

    /// Output file path
    #[arg(short, long, default_value = "output.ppm")]
    pub output: String,
}