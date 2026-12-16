using System;
using System.Collections.Generic;

namespace Hammerfest.Points
{
    public enum Standing
    {
        Even,
        Ahead,
        Behind,
    }

    /// <summary>One level, as the player reads it.</summary>
    public sealed class LevelRow
    {
        public LevelRow(string level, string points, string gap, bool isCurrent)
        {
            Level = level;
            Points = points;
            Gap = gap;
            IsCurrent = isCurrent;
        }

        public string Level { get; }
        public string Points { get; }
        public string Gap { get; }
        public bool IsCurrent { get; }
    }

    /// <summary>
    /// What the table shows. It knows nothing of LiveSplit, so its tests need
    /// no Windows.
    /// </summary>
    public static class PointsTable
    {
        private const int LevelsAfterTheCurrentOne = 1;
        private const char WordJoiner = '⁠';

        /// <summary>
        /// The first level to show, so that the current one stays in sight
        /// with the one that follows.
        /// </summary>
        public static int FirstVisibleLevel(int levelCount, int currentLevel, int visibleLevels)
        {
            int last = Math.Max(0, levelCount - visibleLevels);
            int wanted = currentLevel + LevelsAfterTheCurrentOne - visibleLevels + 1;
            return Math.Min(Math.Max(0, wanted), last);
        }

        /// <summary>
        /// The row of a level. LiveSplit copies the variables of the module
        /// into a level when it is left, so the current one reads the live ones.
        /// </summary>
        public static LevelRow RowOf(
            string level,
            int index,
            int currentLevel,
            IReadOnlyDictionary<string, string> kept,
            IReadOnlyDictionary<string, string> live)
        {
            bool isCurrent = index == currentLevel;
            IReadOnlyDictionary<string, string> variables = isCurrent ? live : kept;
            return new LevelRow(
                level,
                TextOf(variables, "Level points"),
                TextOf(variables, "Gap"),
                isCurrent);
        }

        /// <summary>
        /// The text of a variable, or nothing. The mark that opens the score
        /// is for the font of LiveSplit One.
        /// </summary>
        public static string TextOf(IReadOnlyDictionary<string, string> variables, string name)
        {
            return variables.TryGetValue(name, out string text) && text != null
                ? text.TrimStart(WordJoiner)
                : "";
        }

        /// <summary>
        /// How much to shrink a text so that it fits. LiveSplit cuts a text
        /// that is too long, and a number that lost its last digits is a lie.
        /// </summary>
        public static float ScaleToFit(float textWidth, float availableWidth)
        {
            return textWidth > availableWidth ? availableWidth / textWidth : 1;
        }

        public static Standing StandingOf(string gap)
        {
            if (gap.StartsWith("+", StringComparison.Ordinal))
            {
                return Standing.Ahead;
            }

            return gap.StartsWith("−", StringComparison.Ordinal) ? Standing.Behind : Standing.Even;
        }
    }
}
