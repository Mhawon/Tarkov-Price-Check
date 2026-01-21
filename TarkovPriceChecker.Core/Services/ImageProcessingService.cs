using OpenCvSharp;

namespace TarkovPriceChecker.Core.Services
{
    public class ImageProcessingService : IDisposable
    {
        private readonly Mat _anchorTemplate;
        // Configuration des offsets (A ajuster selon la resolution et l'UI)
        // Offset X/Y du début du texte par rapport au coin haut-gauche de l'anchor
        private int _textOffsetX = 50; 
        private int _textOffsetY = -10; // Si l'anchor est en dessous du titre, ou ajuster
        
        // Taille de la zone de texte à capturer
        private int _textWidth = 400;
        private int _textHeight = 40;

        public ImageProcessingService(string anchorPath)
        {
            if (!File.Exists(anchorPath))
            {
                // Creation d'un dummy anchor si pas présent pour éviter le crash au start du dev
                using var dummy = new Mat(20, 20, MatType.CV_8UC3, Scalar.Red);
                dummy.ImWrite(anchorPath);
                Console.WriteLine($"[Warning] Anchor image created at {anchorPath}. Replace it with real UI element.");
            }
            _anchorTemplate = Cv2.ImRead(anchorPath, ImreadModes.Color);
        }

        public Mat? ExtractTitleRegion(string screenshotPath, double threshold = 120.0, double scale = 2.0, bool invert = true, int textWidth = 650)
        {
            if (!File.Exists(screenshotPath)) 
            {
                Console.WriteLine($"[Error] Screenshot not found: {screenshotPath}");
                return null;
            }

            using var screen = Cv2.ImRead(screenshotPath, ImreadModes.Color);
            using var screenGray = new Mat();
            using var templateGray = new Mat();
            
            Cv2.CvtColor(screen, screenGray, ColorConversionCodes.BGR2GRAY);
            Cv2.CvtColor(_anchorTemplate, templateGray, ColorConversionCodes.BGR2GRAY);
            
            // 1. Template Matching
            using var result = new Mat();
            Cv2.MatchTemplate(screenGray, templateGray, result, TemplateMatchModes.CCoeffNormed);
            
            double minVal, maxVal;
            Point minLoc, maxLoc;
            Cv2.MinMaxLoc(result, out minVal, out maxVal, out minLoc, out maxLoc);

            // Log pour debug
            Console.WriteLine($"[Anchor Search] Best match: {maxVal:F3} at {maxLoc}");

            if (maxVal < 0.75) // Légère réduction du seuil si besoin, mais 0.8 est généralement ok
            {
                return null;
            }

            // 2. Calcul de la ROI
            int roiX = maxLoc.X + _anchorTemplate.Width + 5;
            int roiY = maxLoc.Y - 5;
            
            roiX = Math.Max(0, roiX);
            roiY = Math.Max(0, roiY);
            int safeWidth = Math.Min(textWidth, screen.Width - roiX);
            int safeHeight = Math.Min(_textHeight, screen.Height - roiY);

            if (safeWidth <= 0 || safeHeight <= 0) return null;

            var titleRect = new Rect(roiX, roiY, safeWidth, safeHeight);
            
            // 3. Extraction et Pré-traitement dynamique
            var roi = new Mat(screen, titleRect);
            var processed = new Mat();

            // Gris
            Cv2.CvtColor(roi, processed, ColorConversionCodes.BGR2GRAY);
            
            // Upscale Dynamique
            if (scale != 1.0)
            {
                Cv2.Resize(processed, processed, new Size(processed.Width * scale, processed.Height * scale), 0, 0, InterpolationFlags.Cubic);
            }

            // Binarisation Dynamique
            Cv2.Threshold(processed, processed, threshold, 255, ThresholdTypes.Binary);

            // Inversion Dynamique
            if (invert)
            {
                Cv2.BitwiseNot(processed, processed);
            }

            return processed;
        }

        public void Dispose()
        {
            _anchorTemplate?.Dispose();
        }
    }
}
