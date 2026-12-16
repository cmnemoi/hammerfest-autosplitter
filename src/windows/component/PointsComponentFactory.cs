using System;

using Hammerfest.Points;

using LiveSplit.Model;
using LiveSplit.UI.Components;

[assembly: ComponentFactory(typeof(PointsComponentFactory))]

namespace Hammerfest.Points
{
    public sealed class PointsComponentFactory : IComponentFactory
    {
        public string ComponentName => "Hammerfest : partie à points";
        public string Description => "Les points de chaque niveau, l'écart avec le record, et le score.";
        public ComponentCategory Category => ComponentCategory.List;

        public IComponent Create(LiveSplitState state) => new PointsComponent();

        // LiveSplit looks for updates there, and finds none.
        public string UpdateName => ComponentName;
        public string XMLURL => "";
        public string UpdateURL => "";
        public Version Version => typeof(PointsComponentFactory).Assembly.GetName().Version;
    }
}
