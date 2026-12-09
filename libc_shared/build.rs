fn main() {
  println!("cargo:rustc-link-arg=-nostdlib");
  println!("cargo:rustc-link-arg=-nodefaultlibs");
  println!("cargo:rustc-link-arg=-nostartfiles");
  println!("cargo:rustc-link-arg=-ffreestanding");
}
