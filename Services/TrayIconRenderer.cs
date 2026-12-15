using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.Runtime.InteropServices;

namespace MrTypist.Services;

/// <summary>
/// Renders a large, borderless raw WPM number icon for the Windows system tray
/// with proper Win32 HICON cleanup.
/// </summary>
public sealed class TrayIconRenderer : IDisposable
{
    private IntPtr _currentHandle = IntPtr.Zero;
    private Icon? _currentIcon;
    private int _lastWpm = -1;
    private bool _lastIsTyping;

    public Icon? RenderIfChanged(int liveWpm, bool isTyping)
    {
        if (liveWpm == _lastWpm && isTyping == _lastIsTyping && _currentIcon != null)
        {
            return null;
        }

        _lastWpm = liveWpm;
        _lastIsTyping = isTyping;

        string text = Math.Clamp(liveWpm, 0, 999).ToString();

        using var bmp = new Bitmap(32, 32);
        using (var g = Graphics.FromImage(bmp))
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
            g.Clear(Color.Transparent);

            Color fg = isTyping
                ? Color.FromArgb(255, 52, 211, 153)
                : Color.FromArgb(255, 229, 231, 235);

            float fontSize = text.Length switch
            {
                1 => 30f,
                2 => 23f,
                _ => 16.5f
            };

            using var font = new Font("Segoe UI", fontSize, FontStyle.Bold, GraphicsUnit.Pixel);
            using var textBrush = new SolidBrush(fg);
            using var format = new StringFormat(StringFormatFlags.NoClip)
            {
                Alignment = StringAlignment.Center,
                LineAlignment = StringAlignment.Center
            };

            g.DrawString(text, font, textBrush, new RectangleF(-2, 0, 36, 33), format);
        }

        IntPtr newHandle = bmp.GetHicon();
        Icon newIcon = Icon.FromHandle(newHandle);

        ReleaseCurrentIcon();
        _currentHandle = newHandle;
        _currentIcon = newIcon;
        return newIcon;
    }

    private void ReleaseCurrentIcon()
    {
        _currentIcon?.Dispose();
        _currentIcon = null;
        if (_currentHandle != IntPtr.Zero)
        {
            DestroyIcon(_currentHandle);
            _currentHandle = IntPtr.Zero;
        }
    }

    public void Dispose() => ReleaseCurrentIcon();

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool DestroyIcon(IntPtr hIcon);
}
