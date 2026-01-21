using System;
using System.IO;
using System.Text.Json;
using System.Windows.Input;

namespace TarkovPriceChecker.UI
{
    public class UserSettings
    {
        public double Threshold { get; set; }
        public double ScaleFactor { get; set; }
        public bool InvertImage { get; set; }
        public int TextWidth { get; set; }
        public string Language { get; set; } = "fr";
        public Key Hotkey { get; set; }
    }

    public static class SettingsManager
    {
        private static readonly string SettingsPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "settings.json");

        public static void Load()
        {
            try
            {
                if (File.Exists(SettingsPath))
                {
                    string json = File.ReadAllText(SettingsPath);
                    var settings = JsonSerializer.Deserialize<UserSettings>(json);
                    if (settings != null)
                    {
                        ProcessingConfig.Threshold = settings.Threshold;
                        ProcessingConfig.ScaleFactor = settings.ScaleFactor;
                        ProcessingConfig.InvertImage = settings.InvertImage;
                        ProcessingConfig.TextWidth = settings.TextWidth;
                        ProcessingConfig.Language = settings.Language;
                        ProcessingConfig.Hotkey = settings.Hotkey;
                    }
                }
            }
            catch { /* Ignore errors on load */ }
        }

        public static void Save()
        {
            try
            {
                var settings = new UserSettings
                {
                    Threshold = ProcessingConfig.Threshold,
                    ScaleFactor = ProcessingConfig.ScaleFactor,
                    InvertImage = ProcessingConfig.InvertImage,
                    TextWidth = ProcessingConfig.TextWidth,
                    Language = ProcessingConfig.Language,
                    Hotkey = ProcessingConfig.Hotkey
                };
                string json = JsonSerializer.Serialize(settings, new JsonSerializerOptions { WriteIndented = true });
                File.WriteAllText(SettingsPath, json);
            }
            catch { /* Ignore errors on save */ }
        }
    }
}