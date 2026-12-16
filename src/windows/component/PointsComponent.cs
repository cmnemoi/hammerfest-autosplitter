using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Windows.Forms;
using System.Xml;

using LiveSplit.Model;
using LiveSplit.UI;
using LiveSplit.UI.Components;

using LayoutSettings = LiveSplit.Options.LayoutSettings;

namespace Hammerfest.Points
{
    /// <summary>
    /// The points of each level, the score, and how the game ended. The table
    /// of LiveSplit 1.8.37 can only show times.
    ///
    /// @spec points::windows-has-its-own-table
    /// </summary>
    public sealed class PointsComponent : IComponent
    {
        private const int VisibleLevels = 16;
        private const float RowHeight = 24;
        private const float ScoreHeight = 48;
        private const float Margin = 7;
        private const float PointsWidth = 96;
        private const float GapWidth = 112;
        private const float ScoreScale = 2;

        private static readonly Color OddRow = Color.FromArgb(10, 255, 255, 255);
        private static readonly Color CurrentRowTop = Color.FromArgb(51, 115, 244);
        private static readonly Color CurrentRowBottom = Color.FromArgb(21, 53, 116);

        private readonly GraphicsCache shown = new GraphicsCache();
        private List<LevelRow> rows = new List<LevelRow>();
        private string score = "";
        private string game = "";

        public string ComponentName => "Hammerfest : partie à points";
        public float VerticalHeight => (RowHeight * (VisibleLevels + 2)) + ScoreHeight;
        public float MinimumHeight => VerticalHeight;
        public float HorizontalWidth => 300;
        public float MinimumWidth => 240;
        public float PaddingTop => 0;
        public float PaddingBottom => 0;
        public float PaddingLeft => 0;
        public float PaddingRight => 0;
        public IDictionary<string, Action> ContextMenuControls => null;

        public void Update(IInvalidator invalidator, LiveSplitState state, float width, float height, LayoutMode mode)
        {
            Dictionary<string, string> live = LiveVariablesOf(state);
            int first = PointsTable.FirstVisibleLevel(state.Run.Count, state.CurrentSplitIndex, VisibleLevels);
            rows = state.Run
                .Skip(first)
                .Take(VisibleLevels)
                .Select((segment, offset) => PointsTable.RowOf(
                    segment.Name, first + offset, state.CurrentSplitIndex, segment.CustomVariableValues, live))
                .ToList();
            score = PointsTable.TextOf(live, "Score");
            game = PointsTable.TextOf(live, "Game");

            shown.Restart();
            shown["rows"] = string.Join("\n", rows.Select(row => $"{row.Level}|{row.Points}|{row.Gap}|{row.IsCurrent}"));
            shown["score"] = score;
            shown["game"] = game;
            if (shown.HasChanged)
            {
                invalidator?.Invalidate(0, 0, width, height);
            }
        }

        public void DrawVertical(Graphics graphics, LiveSplitState state, float width, Region clipRegion)
        {
            LayoutSettings settings = state.LayoutSettings;
            float y = 0;
            DrawRow(graphics, settings, y, width, "Niveau", "Points", "Écart", settings.TextColor);
            y += RowHeight;

            for (int index = 0; index < VisibleLevels; index++, y += RowHeight)
            {
                if (index % 2 == 0)
                {
                    Fill(graphics, OddRow, OddRow, y, width);
                }

                if (index >= rows.Count)
                {
                    continue;
                }

                LevelRow row = rows[index];
                if (row.IsCurrent)
                {
                    Fill(graphics, CurrentRowTop, CurrentRowBottom, y, width);
                }

                DrawRow(graphics, settings, y, width, row.Level, row.Points, row.Gap, ColourOf(row.Gap, settings));
            }

            using (var large = new Font(
                settings.TimesFont.FontFamily,
                settings.TimesFont.Size * ScoreScale,
                FontStyle.Bold,
                settings.TimesFont.Unit))
            {
                DrawText(graphics, settings, "Score", settings.TextFont, settings.TextColor, Margin, y, width, ScoreHeight, StringAlignment.Near);
                DrawText(graphics, settings, score, large, settings.TextColor, Margin, y, width - (2 * Margin), ScoreHeight, StringAlignment.Far);
            }

            y += ScoreHeight;
            DrawText(graphics, settings, game, settings.TextFont, settings.TextColor, 0, y, width, RowHeight, StringAlignment.Center);
        }

        public void DrawHorizontal(Graphics graphics, LiveSplitState state, float height, Region clipRegion) =>
            DrawVertical(graphics, state, HorizontalWidth, clipRegion);

        public Control GetSettingsControl(LayoutMode mode) => null;

        public XmlNode GetSettings(XmlDocument document) => document.CreateElement("Settings");

        public void SetSettings(XmlNode settings)
        {
        }

        public int GetSettingsHashCode() => 0;

        public void Dispose()
        {
        }

        private static Dictionary<string, string> LiveVariablesOf(LiveSplitState state)
        {
            var live = new Dictionary<string, string>();
            foreach (string name in new[] { "Level points", "Gap", "Score", "Game" })
            {
                if (state.Run.Metadata.CustomVariables.TryGetValue(name, out CustomVariable variable))
                {
                    live[name] = variable.Value;
                }
            }

            return live;
        }

        private static Color ColourOf(string gap, LayoutSettings settings)
        {
            switch (PointsTable.StandingOf(gap))
            {
                case Standing.Ahead:
                    return settings.AheadGainingTimeColor;
                case Standing.Behind:
                    return settings.BehindLosingTimeColor;
                default:
                    return settings.TextColor;
            }
        }

        private static void Fill(Graphics graphics, Color top, Color bottom, float y, float width)
        {
            using (var brush = new LinearGradientBrush(new PointF(0, y), new PointF(0, y + RowHeight), top, bottom))
            {
                graphics.FillRectangle(brush, 0, y, width, RowHeight);
            }
        }

        private static void DrawRow(
            Graphics graphics, LayoutSettings settings, float y, float width,
            string level, string points, string gap, Color gapColour)
        {
            float gapLeft = width - Margin - GapWidth;
            float pointsLeft = gapLeft - PointsWidth;
            DrawText(graphics, settings, level, settings.TextFont, settings.TextColor, Margin, y, pointsLeft - Margin, RowHeight, StringAlignment.Near);
            DrawText(graphics, settings, points, settings.TimesFont, settings.TextColor, pointsLeft, y, PointsWidth, RowHeight, StringAlignment.Far);
            DrawText(graphics, settings, gap, settings.TimesFont, gapColour, gapLeft, y, GapWidth, RowHeight, StringAlignment.Far);
        }

        private static void DrawText(
            Graphics graphics, LayoutSettings settings, string text, Font font, Color colour,
            float x, float y, float width, float height, StringAlignment alignment)
        {
            if (text.Length == 0)
            {
                return;
            }

            float scale = PointsTable.ScaleToFit(graphics.MeasureString(text, font).Width, width);
            using (var fitting = new Font(font.FontFamily, font.Size * scale, font.Style, font.Unit))
            using (var brush = new SolidBrush(colour))
            {
                var label = new SimpleLabel(text, x, y, fitting, brush, width, height, alignment, StringAlignment.Center)
                {
                    HasShadow = settings.DropShadows,
                    ShadowColor = settings.ShadowsColor,
                    OutlineColor = settings.TextOutlineColor,
                };
                label.Draw(graphics);
            }
        }
    }
}
