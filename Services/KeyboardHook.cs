using System.Diagnostics;
using System.Runtime.InteropServices;
using MrTypist.Domain;

namespace MrTypist.Services;

/// <summary>
/// Global low-level keyboard hook that emits coarse key categories
/// without ever logging or storing typed characters.
/// </summary>
public sealed class KeyboardHook : IDisposable
{
    private const int WH_KEYBOARD_LL = 13;
    private const int WM_KEYDOWN = 0x0100;
    private const int WM_KEYUP = 0x0101;
    private const int WM_SYSKEYDOWN = 0x0104;
    private const int WM_SYSKEYUP = 0x0105;
    private const int VK_PROCESSKEY = 0xE5;
    private const int VK_PACKET = 0xE7;

    private delegate IntPtr LowLevelKeyboardProc(int nCode, IntPtr wParam, IntPtr lParam);

    private readonly LowLevelKeyboardProc _proc;
    private readonly HashSet<int> _pressedKeys = new();
    private IntPtr _hookId = IntPtr.Zero;

    public event Action<KeyCategory>? KeyPressed;

    public KeyboardHook()
    {
        _proc = HookCallback;
    }

    public void Start()
    {
        if (_hookId != IntPtr.Zero) return;

        using var curProcess = Process.GetCurrentProcess();
        using var curModule = curProcess.MainModule;
        IntPtr moduleHandle = curModule != null ? GetModuleHandle(curModule.ModuleName) : IntPtr.Zero;
        _hookId = SetWindowsHookEx(WH_KEYBOARD_LL, _proc, moduleHandle, 0);
    }

    private IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
    {
        if (nCode >= 0)
        {
            int msg = wParam.ToInt32();
            int vkCode = Marshal.ReadInt32(lParam);

            if (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN)
            {
                // VK_PACKET (0xE7) is used by Unicode IMEs (e.g. Avro); each packet is a distinct character.
                if (vkCode == VK_PACKET)
                {
                    KeyPressed?.Invoke(KeyCategory.Letter);
                }
                else if (_pressedKeys.Add(vkCode) && TryClassifyKey(vkCode, out KeyCategory category))
                {
                    KeyPressed?.Invoke(category);
                }
            }
            else if (msg == WM_KEYUP || msg == WM_SYSKEYUP)
            {
                _pressedKeys.Remove(vkCode);
            }
        }

        return CallNextHookEx(_hookId, nCode, wParam, lParam);
    }

    private static bool TryClassifyKey(int vk, out KeyCategory category)
    {
        if (vk == 0x08) // Backspace
        {
            category = KeyCategory.Backspace;
            return true;
        }
        if (vk >= 0x41 && vk <= 0x5A) // A-Z
        {
            category = KeyCategory.Letter;
            return true;
        }
        if ((vk >= 0x30 && vk <= 0x39) || (vk >= 0x60 && vk <= 0x69)) // Digits & Numpad 0-9
        {
            category = KeyCategory.Digit;
            return true;
        }
        if (vk is 0x20 or 0x0D or 0x09) // Space, Enter, Tab
        {
            category = KeyCategory.Whitespace;
            return true;
        }
        if (vk == VK_PROCESSKEY)
        {
            category = KeyCategory.Letter;
            return true;
        }
        if ((vk >= 0x6A && vk <= 0x6F) || (vk >= 0xBA && vk <= 0xC0) || (vk >= 0xDB && vk <= 0xDF) || vk == 0xE2)
        {
            category = KeyCategory.Punctuation;
            return true;
        }

        category = default;
        return false;
    }

    public void Dispose()
    {
        if (_hookId != IntPtr.Zero)
        {
            UnhookWindowsHookEx(_hookId);
            _hookId = IntPtr.Zero;
        }
        _pressedKeys.Clear();
    }

    [DllImport("user32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    private static extern IntPtr SetWindowsHookEx(int idHook, LowLevelKeyboardProc lpfn, IntPtr hMod, uint dwThreadId);

    [DllImport("user32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool UnhookWindowsHookEx(IntPtr hhk);

    [DllImport("user32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    private static extern IntPtr CallNextHookEx(IntPtr hhk, int nCode, IntPtr wParam, IntPtr lParam);

    [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    private static extern IntPtr GetModuleHandle(string? lpModuleName);
}
