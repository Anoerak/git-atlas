use zed_extension_api as zed;

struct GitAtlas;

impl zed::Extension for GitAtlas {
    fn new() -> Self {
        GitAtlas
    }
}

zed::register_extension!(GitAtlas);
