class UpdateNuspecPreview < Formula
  desc "Preview build: sync NuGet dependencies in nuspec files from csproj PackageReference versions"
  homepage "https://github.com/denis-peshkov/update-nuspec-action"
  version "3.1.184-preview"
  url "https://github.com/denis-peshkov/update-nuspec-action/archive/7b6a3cb8035bc5a0c70838dba7cbf5042f38998e.tar.gz"
  sha256 "9bd594e1da7ffd0f926fde6693d2b5cc132c5035affe0f0f6ba0362bf8b1a23e"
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
