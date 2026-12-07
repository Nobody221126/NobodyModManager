using BepInEx;
using BepInEx.Unity.IL2CPP;

#if CONFLICT || INVALID_INCOMPATIBILITY
[BepInPlugin("com.nobodymodmanager.fixture.conflict", "Manager Test Conflict Mod", "1.0.0")]
#if INVALID_INCOMPATIBILITY
[BepInIncompatibility("invalid guid")]
#else
[BepInIncompatibility("com.nobodymodmanager.fixture")]
#endif
public sealed class ConflictPlugin : BasePlugin
{
    public override void Load() => Log.LogInfo("Test conflict mod loaded");
}
#elif MINIMUM
[BepInPlugin("com.nobodymodmanager.fixture.minimum", "Manager Test Minimum Mod", "1.0.0")]
[BepInDependency("com.nobodymodmanager.fixture", ">=1.1.0")]
public sealed class MinimumPlugin : BasePlugin
{
    public override void Load() => Log.LogInfo("Test minimum mod loaded");
}
#elif DEPENDENT
[BepInPlugin("com.nobodymodmanager.fixture.dependent", "Manager Test Dependent Mod", "1.0.0")]
[BepInDependency("com.nobodymodmanager.fixture", ">=1.0.0")]
[BepInDependency("com.nobodymodmanager.fixture.missing", BepInDependency.DependencyFlags.SoftDependency)]
public sealed class DependentPlugin : BasePlugin
{
    public override void Load() => Log.LogInfo("Test dependent mod loaded");
}
#else
#if FIXTURE_1_1_0
[BepInPlugin("com.nobodymodmanager.fixture", "Manager Test Mod", "1.1.0")]
#else
[BepInPlugin("com.nobodymodmanager.fixture", "Manager Test Mod", "1.0.0")]
#endif
public sealed class FixturePlugin : BasePlugin
{
    public override void Load() => Log.LogInfo("Test mod loaded");
}
#endif
