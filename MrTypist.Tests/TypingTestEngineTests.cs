using MrTypist.Domain;

namespace MrTypist.Tests;

public sealed class TypingTestEngineTests
{
    [Fact]
    public void WordTest_CompletesWithPerfectAccuracy_WhenTypedExactly()
    {
        double time = 100.0;
        var engine = new TypingTestEngine(() => time);
        engine.Start(TestMode.Words10, TestContentType.Words, "hello world");

        foreach (char c in "hello world")
        {
            engine.TypeChar(c);
            time += 0.15;
        }

        Assert.True(engine.IsFinished);
        Assert.NotNull(engine.LastResult);
        Assert.Equal(100.0, engine.LastResult!.AccuracyPercent, precision: 1);
        Assert.Equal(0, engine.LastResult.ErrorCount);
        Assert.True(engine.LastResult.NetWpm > 40);
    }

    [Fact]
    public void TypingErrors_ReduceNetWpmAndRecordWeakKeys()
    {
        double time = 0.0;
        var engine = new TypingTestEngine(() => time);
        engine.Start(TestMode.Words10, TestContentType.Words, "abc");

        engine.TypeChar('x'); // error on 'a'
        time += 0.2;
        engine.TypeChar('b');
        time += 0.2;
        engine.TypeChar('c');

        Assert.True(engine.IsFinished);
        Assert.NotNull(engine.LastResult);
        Assert.Equal(1, engine.LastResult!.ErrorCount);
        Assert.True(engine.LastResult.NetWpm < engine.LastResult.RawWpm);
        Assert.Contains(engine.LastResult.WeakKeys, w => w.Key == 'a' && w.Errors == 1);
    }

    [Fact]
    public void TimedTest_FinishesWhenTimeLimitReached()
    {
        double time = 0.0;
        var engine = new TypingTestEngine(() => time);
        engine.Start(TestMode.Time15, TestContentType.Words, "some long enough text for fifteen seconds test");

        engine.TypeChar('s');
        time = 15.1;
        engine.Tick();

        Assert.True(engine.IsFinished);
        Assert.NotNull(engine.LastResult);
        Assert.Equal(15.0, engine.LastResult!.DurationSeconds, precision: 1);
    }
}
