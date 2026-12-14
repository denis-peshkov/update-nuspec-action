class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.0.163-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/124d4e66e57792774491590c38bb702156be07c6.tar.gz"
  sha256 "9e0d4b48636484f63b5b1d30eb10c65520da1602c53bbc9e986c4b74a12e541c"
  license "Apache-2.0"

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
