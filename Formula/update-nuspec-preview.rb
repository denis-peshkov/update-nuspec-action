class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.0.161-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/fae376dc4cbfef860d95f9f733869271b7303f95.tar.gz"
  sha256 "27351ab984c2be338cc195aa3beab8089b2202022f8ea0ebbecffdc8cc515e06"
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
