using MrTypist.Domain;

namespace MrTypist.Tests;

public sealed class TypingTrackerTests
{
    [Fact]
    public void LiveWpm_StaysZero_OnFewerThanThreeKeys()
    {
        double time = 10.0;
        var tracker = new TypingTracker(() => time);

        tracker.RecordKeystroke(KeyCategory.Letter);
        time += 0.15;
        tracker.RecordKeystroke(KeyCategory.Letter);

        var stats = tracker.GetStats();
        Assert.Equal(0, stats.LiveWpm);
        Assert.Equal(2, stats.TotalKeys);
    }

    [Fact]
    public void LiveWpm_RampsUp_AfterThreeKeysAndUpdatesPeakAtFive()
    {
        double time = 0.0;
        var tracker = new TypingTracker(() => time);

        for (int i = 0; i < 6; i++)
        {
            tracker.RecordKeystroke(KeyCategory.Letter);
            time += 0.15;
        }

        var stats = tracker.GetStats();
        Assert.True(stats.LiveWpm > 0);
        Assert.True(stats.PeakWpm > 0);
        Assert.True(stats.IsTyping);
        Assert.Equal(6, stats.LettersCount);
    }

    [Fact]
    public void LiveWpm_DecaysToZero_AfterStopDelay()
    {
        double time = 0.0;
        var tracker = new TypingTracker(() => time);

        for (int i = 0; i < 6; i++)
        {
            tracker.RecordKeystroke(KeyCategory.Letter);
            time += 0.12;
        }
        Assert.True(tracker.GetStats().LiveWpm > 0);

        // Advance past 1.5s StopDecayDelaySeconds and tick several times
        time += 2.0;
        for (int i = 0; i < 15; i++)
        {
            time += 0.1;
            tracker.GetStats();
        }

        var settled = tracker.GetStats();
        Assert.False(settled.IsTyping);
        Assert.Equal(0, settled.LiveWpm);
    }

    [Fact]
    public void BackspaceRatio_And_InterKeyCadence_AreTrackedAccurately()
    {
        double time = 0.0;
        var tracker = new TypingTracker(() => time);

        tracker.RecordKeystroke(KeyCategory.Letter);
        time += 0.2;
        tracker.RecordKeystroke(KeyCategory.Letter);
        time += 0.2;
        tracker.RecordKeystroke(KeyCategory.Backspace);
        time += 0.2;
        tracker.RecordKeystroke(KeyCategory.Whitespace);

        var stats = tracker.GetStats();
        Assert.Equal(4, stats.TotalKeys);
        Assert.Equal(1, stats.BackspaceCount);
        Assert.Equal(25.0, stats.BackspaceRatio, precision: 1);
        Assert.Equal(200.0, stats.AvgInterKeyMs, precision: 1);
        Assert.Equal(4, stats.LongestBurstKeys);
    }

    [Fact]
    public void BurstsAndPauses_AreTrackedAcrossIdleGaps()
    {
        double time = 0.0;
        var tracker = new TypingTracker(() => time);

        for (int i = 0; i < 5; i++) { tracker.RecordKeystroke(KeyCategory.Letter); time += 0.1; }
        time += 2.0; // pause > 1.5s
        for (int i = 0; i < 3; i++) { tracker.RecordKeystroke(KeyCategory.Letter); time += 0.1; }

        var stats = tracker.GetStats();
        Assert.Equal(1, stats.PauseCount);
        Assert.Equal(5, stats.LongestBurstKeys);
        Assert.Equal(4.0, stats.AvgBurstKeys, precision: 1);
    }
}
