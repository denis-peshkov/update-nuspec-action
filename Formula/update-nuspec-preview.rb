class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.0.159-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/3b80bf2bd9f32ee08ed21a4c62e0fdb5449f687d.tar.gz"
  sha256 "e3ff412e56bac6e1e6b9253a548c2000933979687f7121d07be978be3c16b5e8"
  license "MIT"

  depends_on "rust" => :build

  def install
    cd "update-nuspec" do
      system "cargo", "install", *std_cargo_args
    end
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/update-nuspec --version")
  end
end
