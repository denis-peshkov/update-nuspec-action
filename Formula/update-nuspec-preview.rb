class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.1.182-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/e6182b038fc7329de778cf369094a3d0bace6754.tar.gz"
  sha256 "c3cfccbc6e5dd0159a8d405ae82d58ee886f15cb5ff5d8698da667c927cb50fe"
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
