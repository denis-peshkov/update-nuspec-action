class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.1.181-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/e86a9c1d62ba9a3e483b65c97995328f951dab0b.tar.gz"
  sha256 "49e38dc6f8bd8de5ff5c0b50576357883dbc73b6ed20160b6328f71fab5ef97e"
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
