/// Shows a drawing from the drive that owns this document or project.
///
/// - path (str): The drawing's folder path and title, such as `"Folder/My drawing"` or
///   `"/Folder/My drawing"`.
///   Write it as one string literal, because the server reads it from the source to
///   know which drawings to send.
/// - ..args: Any other arguments of `image`, such as `width` or `alt`.
#let drawing(path, ..args) = {
  let key = if path.ends-with(".drawing") { path } else { path + ".drawing" }
  if key not in sys.inputs {
    let other = if key.starts-with("/") { key.slice(1) } else { "/" + key }
    if other in sys.inputs { key = other }
  }
  if key not in sys.inputs {
    panic("There is no drawing at " + repr(path.trim(".drawing", at: end)) + ". Use its folder path and title, such as \"Folder/My drawing\".")
  }
  image(sys.inputs.at(key), format: "svg", ..args)
}
