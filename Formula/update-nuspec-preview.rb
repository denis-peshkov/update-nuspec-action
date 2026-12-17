class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.1.186-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/d1ed0d1ec658af6758b1c3ae4ea7a0612719d76d.tar.gz"
  sha256 "36c1beb361ced71ae193212b15e106b71384324e642576c88f0e58ba1cc25c86"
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
