using System.Collections.Generic;

using Hammerfest.Points;

using Xunit;

public class PointsTableTests
{
    private const int VisibleLevels = 16;
    private static readonly Dictionary<string, string> Nothing = new();

    private static Dictionary<string, string> Won(string points, string gap) =>
        new() { ["Level points"] = points, ["Gap"] = gap };

    /// @spec points.windows::the-current-level-stays-in-sight
    [Theory]
    [InlineData(-1, 0)] // no game
    [InlineData(0, 0)]
    [InlineData(14, 0)]
    [InlineData(15, 1)]
    [InlineData(93, 79)]
    [InlineData(94, 79)]
    [InlineData(95, 79)] // after the elevator
    public void FollowsTheCurrentLevel(int currentLevel, int firstVisible) =>
        Assert.Equal(firstVisible, PointsTable.FirstVisibleLevel(95, currentLevel, VisibleLevels));

    /// @spec points.windows::the-current-level-stays-in-sight
    [Theory]
    [InlineData(0)]
    [InlineData(1)]
    [InlineData(15)]
    public void ShowsAShortFileWhole(int levelCount) =>
        Assert.Equal(0, PointsTable.FirstVisibleLevel(levelCount, levelCount, VisibleLevels));

    /// @spec points.windows::a-level-left-keeps-its-points
    [Fact]
    public void ALevelLeftKeepsItsPoints()
    {
        LevelRow row = PointsTable.RowOf("10", 1, 2, kept: Won("1 500", "+500"), live: Won("20", "−80"));

        Assert.Equal(("10", "1 500", "+500", false), (row.Level, row.Points, row.Gap, row.IsCurrent));
    }

    /// @spec points.windows::the-current-level-is-live
    [Fact]
    public void TheCurrentLevelIsLive()
    {
        LevelRow row = PointsTable.RowOf("11", 2, 2, kept: Nothing, live: Won("20", "−80"));

        Assert.Equal(("11", "20", "−80", true), (row.Level, row.Points, row.Gap, row.IsCurrent));
    }

    /// @spec points.windows::a-level-never-played-is-empty
    [Fact]
    public void ALevelNeverPlayedIsEmpty()
    {
        LevelRow row = PointsTable.RowOf("43", 5, 2, kept: Nothing, live: Won("20", "−80"));

        Assert.Equal(("", ""), (row.Points, row.Gap));
    }

    /// @spec points.windows::the-gap-has-a-colour
    [Theory]
    [InlineData("+500", Standing.Ahead)]
    [InlineData("−1 300", Standing.Behind)]
    [InlineData("0", Standing.Even)]
    [InlineData("-", Standing.Even)] // unknown, and not a minus
    [InlineData("", Standing.Even)]
    public void TheSignSaysTheStanding(string gap, Standing standing) =>
        Assert.Equal(standing, PointsTable.StandingOf(gap));

    /// @spec points.windows::a-long-number-is-never-cut
    [Theory]
    [InlineData(50, 1)]
    [InlineData(100, 1)]
    [InlineData(200, 0.5)]
    [InlineData(0, 1)]
    public void ALongTextShrinks(float textWidth, float scale) =>
        Assert.Equal(scale, PointsTable.ScaleToFit(textWidth, availableWidth: 100));

    /// @spec points.windows::the-mark-of-the-score-is-dropped
    [Fact]
    public void TheMarkOfTheScoreIsDropped() =>
        Assert.Equal("1 200", PointsTable.TextOf(new Dictionary<string, string> { ["Score"] = "⁠1 200" }, "Score"));

    /// @spec points.windows::a-level-never-played-is-empty
    [Fact]
    public void AVariableWithoutAValueIsEmpty() =>
        Assert.Equal("", PointsTable.TextOf(new Dictionary<string, string> { ["Score"] = null }, "Score"));
}
