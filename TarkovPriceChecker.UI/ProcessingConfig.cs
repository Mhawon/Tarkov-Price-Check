using System.Windows.Input;

namespace TarkovPriceChecker.UI
{
    public static class ProcessingConfig
    {
        // Valeurs par défaut
        public static double Threshold { get; set; } = 120.0;
        public static double ScaleFactor { get; set; } = 2.0;
        public static bool InvertImage { get; set; } = true;
        
        // Zone de capture
        public static int TextWidth { get; set; } = 650;
        public static int TextOffsetX { get; set; } = 5;

        // Paramètres de langue (fr ou en)
        public static string Language { get; set; } = "en";

        // Hotkey (par défaut F2)
        public static Key Hotkey { get; set; } = Key.F2;
    }
}