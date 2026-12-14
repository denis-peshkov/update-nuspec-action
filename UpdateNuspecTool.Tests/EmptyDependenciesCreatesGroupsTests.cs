namespace UpdateNuspecTool.Tests;

[TestFixture]
public sealed class EmptyDependenciesCreatesGroupsTests
{
    [Test]
    public void Process_empty_dependencies_creates_groups_for_all_TargetFrameworks()
    {
        var workspace = TestWorkspace.CreateEmpty();
        var csprojSource = Path.Combine(
            TestContext.CurrentContext.TestDirectory,
            "TestData",
            "Cross.Messaging.csproj");
        File.Copy(csprojSource, Path.Combine(workspace, "Cross.Messaging.csproj"));

        var nuspecPath = Path.Combine(workspace, "Cross.Messaging.nuspec");
        File.WriteAllText(
            nuspecPath,
            """
            <?xml version="1.0" encoding="utf-8"?>
            <package xmlns="http://schemas.microsoft.com/packaging/2012/06/nuspec.xsd">
              <metadata>
                <id>Cross.Messaging</id>
                <version>1.0.0</version>
                <authors>test</authors>
                <description>empty deps</description>
                <dependencies>
                </dependencies>
              </metadata>
            </package>
            """);

        NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: false);

        var document = XDocument.Load(nuspecPath);
        var groups = document
            .Descendants()
            .Where(e => e.Name.LocalName == "group")
            .Select(e => e.Attribute("targetFramework")!.Value)
            .ToList();

        groups.Should().Equal(
            "netstandard2.1",
            "net6.0",
            "net7.0",
            "net8.0",
            "net9.0",
            "net10.0");

        document.Descendants()
            .Where(e => e.Name.LocalName == "dependency" && e.Parent?.Name.LocalName == "dependencies")
            .Should()
            .BeEmpty("empty <dependencies> must not become a flat list");

        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "netstandard2.1", "Microsoft.Extensions.Configuration")
            .Should()
            .Be("8.0.0");
        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net9.0", "Microsoft.Extensions.Configuration")
            .Should()
            .Be("9.0.15");
        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net10.0", "Microsoft.Extensions.Configuration")
            .Should()
            .Be("10.0.7");
        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net7.0", "Microsoft.Extensions.Configuration.Binder")
            .Should()
            .Be("8.0.2");
        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net9.0", "Microsoft.Extensions.Configuration.Binder")
            .Should()
            .BeNull();
    }

    [Test]
    public void Process_empty_dependencies_dry_run_does_not_write_groups()
    {
        var workspace = TestWorkspace.CreateEmpty();
        var csprojSource = Path.Combine(
            TestContext.CurrentContext.TestDirectory,
            "TestData",
            "Cross.Messaging.csproj");
        File.Copy(csprojSource, Path.Combine(workspace, "Cross.Messaging.csproj"));

        var nuspecPath = Path.Combine(workspace, "Cross.Messaging.nuspec");
        var original = """
            <?xml version="1.0" encoding="utf-8"?>
            <package xmlns="http://schemas.microsoft.com/packaging/2012/06/nuspec.xsd">
              <metadata>
                <id>Cross.Messaging</id>
                <version>1.0.0</version>
                <authors>test</authors>
                <description>empty deps</description>
                <dependencies>
                </dependencies>
              </metadata>
            </package>
            """;
        File.WriteAllText(nuspecPath, original);

        NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: true);

        XDocument.Load(nuspecPath)
            .Descendants()
            .Where(e => e.Name.LocalName == "group")
            .Should()
            .BeEmpty();
    }

    [Test]
    public void Process_empty_dependencies_single_tfm_writes_flat()
    {
        var workspace = TestWorkspace.CreateEmpty();
        var nuspecPath = Path.Combine(workspace, "Sample.nuspec");
        File.WriteAllText(
            nuspecPath,
            """
            <?xml version="1.0" encoding="utf-8"?>
            <package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
              <metadata>
                <id>Sample</id>
                <version>1.0.0</version>
                <dependencies>
                </dependencies>
              </metadata>
            </package>
            """);
        File.WriteAllText(
            Path.Combine(workspace, "Sample.csproj"),
            """
            <Project Sdk="Microsoft.NET.Sdk">
              <PropertyGroup>
                <TargetFramework>net8.0</TargetFramework>
              </PropertyGroup>
              <ItemGroup>
                <PackageReference Include="Sample.Package" Version="2.0.0" />
              </ItemGroup>
            </Project>
            """);

        NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: false);

        var document = XDocument.Load(nuspecPath);
        document.Descendants().Where(e => e.Name.LocalName == "group").Should().BeEmpty();
        NuspecAssertionHelper.GetDependencyVersions(nuspecPath, "Sample.Package")
            .Should()
            .Equal("2.0.0");
    }

    [Test]
    public void Process_flat_syncs_when_csproj_has_no_target_framework_metadata()
    {
        var workspace = TestWorkspace.CreateEmpty();
        var nuspecPath = Path.Combine(workspace, "Sample.nuspec");
        File.WriteAllText(
            nuspecPath,
            """
            <?xml version="1.0" encoding="utf-8"?>
            <package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
              <metadata>
                <id>Sample</id>
                <version>1.0.0</version>
                <dependencies>
                  <dependency id="Sample.Package" version="1.0.0" />
                </dependencies>
              </metadata>
            </package>
            """);
        File.WriteAllText(
            Path.Combine(workspace, "Sample.csproj"),
            """
            <Project Sdk="Microsoft.NET.Sdk">
              <ItemGroup>
                <PackageReference Include="Sample.Package" Version="2.0.0" />
              </ItemGroup>
            </Project>
            """);

        using var capture = ConsoleCapture.Attach();
        NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: false);

        capture.Output.Should().Contain("Updated references 1:");
        capture.Output.Should().NotContain("cannot sync dependencies");
        NuspecAssertionHelper.GetDependencyVersions(nuspecPath, "Sample.Package")
            .Should()
            .Equal("2.0.0");
        XDocument.Load(nuspecPath)
            .Descendants()
            .Where(e => e.Name.LocalName == "group")
            .Should()
            .BeEmpty();
    }

    [Test]
    public void Process_flat_dependencies_multi_tfm_rewrites_as_groups()
    {
        var workspace = TestWorkspace.CreateEmpty();
        var nuspecPath = Path.Combine(workspace, "Sample.nuspec");
        File.WriteAllText(
            nuspecPath,
            """
            <?xml version="1.0" encoding="utf-8"?>
            <package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
              <metadata>
                <id>Sample</id>
                <version>1.0.0</version>
                <dependencies>
                  <dependency id="Sample.Package" version="1.0.0" />
                </dependencies>
              </metadata>
            </package>
            """);
        File.WriteAllText(
            Path.Combine(workspace, "Sample.csproj"),
            """
            <Project Sdk="Microsoft.NET.Sdk">
              <PropertyGroup>
                <TargetFrameworks>net8.0;net9.0</TargetFrameworks>
              </PropertyGroup>
              <PropertyGroup Condition="'$(TargetFramework)' == 'net8.0'">
                <Pkg>8.0.0</Pkg>
              </PropertyGroup>
              <PropertyGroup Condition="'$(TargetFramework)' == 'net9.0'">
                <Pkg>9.0.0</Pkg>
              </PropertyGroup>
              <ItemGroup>
                <PackageReference Include="Sample.Package" Version="$(Pkg)" />
              </ItemGroup>
            </Project>
            """);

        NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: false);

        XDocument.Load(nuspecPath)
            .Descendants()
            .Where(e => e.Name.LocalName == "dependency" && e.Parent?.Name.LocalName == "dependencies")
            .Should()
            .BeEmpty();

        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net8.0", "Sample.Package")
            .Should()
            .Be("8.0.0");
        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net9.0", "Sample.Package")
            .Should()
            .Be("9.0.0");
    }

    [Test]
    public void Process_flat_multi_tfm_reports_deleted_orphan_from_flat_baseline()
    {
        var workspace = TestWorkspace.CreateEmpty();
        var nuspecPath = Path.Combine(workspace, "Sample.nuspec");
        File.WriteAllText(
            nuspecPath,
            """
            <?xml version="1.0" encoding="utf-8"?>
            <package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
              <metadata>
                <id>Sample</id>
                <version>1.0.0</version>
                <dependencies>
                  <dependency id="Sample.Package" version="1.0.0" />
                  <dependency id="Old.Package" version="0.9.0" />
                </dependencies>
              </metadata>
            </package>
            """);
        File.WriteAllText(
            Path.Combine(workspace, "Sample.csproj"),
            """
            <Project Sdk="Microsoft.NET.Sdk">
              <PropertyGroup>
                <TargetFrameworks>net8.0;net9.0</TargetFrameworks>
              </PropertyGroup>
              <ItemGroup>
                <PackageReference Include="Sample.Package" Version="2.0.0" />
              </ItemGroup>
            </Project>
            """);

        using (var dryCapture = ConsoleCapture.Attach())
        {
            NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: true);
            dryCapture.Output.Should().Contain("Deleted references 1:");
            dryCapture.Output.Should().Contain("Old.Package");
            dryCapture.Output.Should().Contain("<group targetFramework=\"net8.0\">");
        }

        XDocument.Load(nuspecPath)
            .Descendants()
            .Any(e => e.Name.LocalName == "dependency"
                      && e.Attribute("id")?.Value == "Old.Package")
            .Should()
            .BeTrue("dry-run must not rewrite nuspec");

        using (var writeCapture = ConsoleCapture.Attach())
        {
            NuspecProcessorHelper.Process(nuspecPath, workspace, dryRun: false);
            writeCapture.Output.Should().Contain("Deleted references 1:");
            writeCapture.Output.Should().Contain("Old.Package");
            writeCapture.Output.Should().Contain("<group targetFramework=\"net8.0\">");
        }

        XDocument.Load(nuspecPath)
            .Descendants()
            .Any(e => e.Name.LocalName == "dependency"
                      && e.Attribute("id")?.Value == "Old.Package")
            .Should()
            .BeFalse();
        NuspecAssertionHelper.GetDependencyVersionInGroup(nuspecPath, "net8.0", "Sample.Package")
            .Should()
            .Be("2.0.0");
    }

    [Test]
    public void GetTargetFrameworks_reads_all_from_TargetFrameworks()
    {
        var project = XDocument.Parse(
            """
            <Project Sdk="Microsoft.NET.Sdk">
              <PropertyGroup>
                <TargetFrameworks>net7.0;net8.0;net9.0</TargetFrameworks>
              </PropertyGroup>
            </Project>
            """);

        Nuspec.CsprojPackageReferenceResolver.GetTargetFrameworks(project)
            .Should()
            .Equal("net7.0", "net8.0", "net9.0");
    }
}
