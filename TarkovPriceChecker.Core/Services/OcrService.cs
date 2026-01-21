using OpenCvSharp;
using Tesseract;

namespace TarkovPriceChecker.Core.Services
{
    public class OcrService : IDisposable
    {
        private readonly TesseractEngine _engine;

        public OcrService(string dataPath)
        {
            // Initialisation de Tesseract en Anglais et Français
            _engine = new TesseractEngine(dataPath, "eng+fra", EngineMode.Default);
            // Configuration pour une seule ligne de texte (PSM 7 = Treat the image as a single text line)
            _engine.DefaultPageSegMode = PageSegMode.SingleLine;
            // Whitelist de caractères élargie : Accents, symboles, parenthèses et guillemets
            _engine.SetVariable("tessedit_char_whitelist", "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789- éèàêçùâôîïëüÀÉÈÀÊÇÙÂÔÎÏËÜ.,'()[]+*/%\"");
        }

        public string PerformOcr(Mat image)
        {
            if (image.Empty()) return string.Empty;

            // Conversion Mat -> Bytes (Tiff ou Png) pour Tesseract
            // C'est le moyen le plus simple de passer de OpenCvSharp à Tesseract sans pointer manipulation complexe
            byte[] imageBytes = image.ToBytes(".png");

            using var img = Pix.LoadFromMemory(imageBytes);
            using var page = _engine.Process(img);
            
            var text = page.GetText();
            
            // Nettoyage post-OCR
            return text.Trim().Replace("\n", " ");
        }

        public void Dispose()
        {
            _engine.Dispose();
        }
    }
}