using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using NHotkey;
using NHotkey.Wpf;
using OpenCvSharp;
using OpenCvSharp.Extensions;
using TarkovPriceChecker.Core.Services;
using Point = System.Drawing.Point;
using Forms = System.Windows.Forms;

namespace TarkovPriceChecker.UI
{
    public partial class MainWindow : System.Windows.Window
    {
        private readonly ImageProcessingService _imgService;
        private readonly OcrService _ocrService;
        private readonly TarkovDevService _apiService;
        private readonly OverlayWindow _overlay;
        private readonly SettingsWindow _settingsWindow; 
        private readonly DispatcherTimer _autoScanTimer;

        private bool _isScanning = false;
        private string _lastExtractedText = string.Empty;
        
        private Key _currentHotkey = Key.F2;
        private bool _isListeningForHotkey = false;

        public MainWindow()
        {
            try
            {
                InitializeComponent();
                SettingsManager.Load(); // Charger les réglages sauvegardés

                string tessDataPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "tessdata");
                string anchorPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "anchor.png");

                _imgService = new ImageProcessingService(anchorPath);
                _ocrService = new OcrService(tessDataPath);
                _apiService = new TarkovDevService();

                _overlay = new OverlayWindow();
                
                _currentHotkey = ProcessingConfig.Hotkey; // Utiliser la hotkey chargée
                
                _settingsWindow = new SettingsWindow(); 
                _settingsWindow.SettingsChanged += () => { 
                    SettingsManager.Save();
                    _ = PerformScan(isAuto: false, isCalibration: true, reprocessLast: true); 
                };
                _settingsWindow.LanguageChanged += async (lang) => { 
                    SettingsManager.Save();
                    await ReloadData(lang); 
                };
                _settingsWindow.SpeedChanged += (ms) => { 
                    if (_autoScanTimer != null) _autoScanTimer.Interval = TimeSpan.FromMilliseconds(ms); 
                };
                _settingsWindow.RequestHotkeyChange += () => { 
                    _isListeningForHotkey = true; 
                    _settingsWindow.SetListeningMode(true);
                };
                _settingsWindow.HotkeyCaptured += (key) => {
                    ProcessingConfig.Hotkey = key;
                    SettingsManager.Save();
                    RegisterHotkey(key);
                    _isListeningForHotkey = false;
                };
                
                _settingsWindow.UpdateHotkeyText(_currentHotkey.ToString());
                ManualHotkeyLabel.Text = $"Manual Scan: [ {_currentHotkey} ]";

                _autoScanTimer = new DispatcherTimer();
                _autoScanTimer.Interval = TimeSpan.FromMilliseconds(1000);
                _autoScanTimer.Tick += AutoScanTimer_Tick;

                RegisterHotkey(_currentHotkey);
                Closing += MainWindow_Closing;
                this.PreviewKeyDown += MainWindow_PreviewKeyDown;

                InitializeCache();
            }
            catch (Exception ex)
            {
                MessageBox.Show($"CRITICAL STARTUP ERROR:\n{ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
                Application.Current.Shutdown();
            }
        }

        private async void InitializeCache()
        {
            UpdateStatus("Loading Database...", "⏳");
            await _apiService.LoadCacheAsync(ProcessingConfig.Language);
            SplashGrid.Visibility = Visibility.Collapsed;
            UpdateStatus("Ready to scan", "🟢");
        }

        private async Task ReloadData(string lang)
        {
            UpdateStatus($"Updating Language ({lang})...", "⏳");
            await _apiService.LoadCacheAsync(lang);
            UpdateStatus("Ready to scan", "🟢");
        }

        // --- Window Management ---
        private void Window_MouseDown(object sender, MouseButtonEventArgs e) { if (e.ChangedButton == MouseButton.Left) this.DragMove(); }
        private void Minimize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;
        private void Close_Click(object sender, RoutedEventArgs e) => Close();

        private void MainWindow_Closing(object? sender, System.ComponentModel.CancelEventArgs e)
        {
            _imgService.Dispose();
            _ocrService.Dispose();
            _apiService.Dispose();
            _overlay.Close();
            _settingsWindow.Close();
        }

        private void Settings_Click(object sender, RoutedEventArgs e)
        {
            _settingsWindow.Show();
            _settingsWindow.Activate();
        }

        // --- Hotkey Logic ---
        private void RegisterHotkey(Key key)
        {
            try
            {
                HotkeyManager.Current.AddOrReplace("ScanItem", key, ModifierKeys.None, OnHotkeyTriggered);
                _currentHotkey = key;
                _settingsWindow.UpdateHotkeyText(key.ToString());
                ManualHotkeyLabel.Text = $"Manual Scan: [ {key} ]";
            }
            catch (Exception ex) { MessageBox.Show($"Error registering hotkey: {ex.Message}"); }
        }

        private void MainWindow_PreviewKeyDown(object sender, KeyEventArgs e)
        {
            // Keeping this for when MainWindow has focus during listening mode
            if (_isListeningForHotkey)
            {
                e.Handled = true;
                if (e.Key == Key.LeftCtrl || e.Key == Key.RightCtrl || e.Key == Key.LeftAlt || 
                    e.Key == Key.RightAlt || e.Key == Key.LeftShift || e.Key == Key.RightShift || 
                    e.Key == Key.System) return;

                RegisterHotkey(e.Key);
                _isListeningForHotkey = false;
                _settingsWindow.SetListeningMode(false);
            }
        }

        private void OnHotkeyTriggered(object? sender, HotkeyEventArgs e)
        {
            _ = PerformScan();
            e.Handled = true;
        }

        // --- Auto Scan Logic ---
        private void AutoOcrToggle_Changed(object sender, RoutedEventArgs e) 
        { 
            if (AutoOcrToggle.IsChecked == true) 
            { 
                _autoScanTimer.Start(); 
                UpdateStatus("Auto-Scan Active", "🤖"); 
            } 
            else 
            { 
                _autoScanTimer.Stop(); 
                UpdateStatus("Ready to scan", "🟢"); 
            } 
        } 

        private async void AutoScanTimer_Tick(object? sender, EventArgs e) { if (!_isScanning) await PerformScan(isAuto: true); }

        private void UpdateStatus(string text, string emoji) { StatusText.Text = text; StatusEmoji.Text = emoji; }

        // --- Core Logic ---
        private async Task PerformScan(bool isAuto = false, bool isCalibration = false, bool reprocessLast = false)
        {
            _isScanning = true;
            if (!isAuto && !isCalibration && !reprocessLast) UpdateStatus("Scanning...", "👁️");

            try
            {
                var screenBounds = Forms.Screen.PrimaryScreen.Bounds;
                
                double thresh = ProcessingConfig.Threshold;
                double scale = ProcessingConfig.ScaleFactor;
                bool invert = ProcessingConfig.InvertImage;
                int tWidth = ProcessingConfig.TextWidth;
                string currentLang = ProcessingConfig.Language;
                
                bool isSettingsOpen = _settingsWindow.IsVisible;

                var result = await Task.Run(() =>
                {
                    try
                    {
                        string tempPath = Path.Combine(Path.GetTempPath(), "tarkov_scan_temp.png");

                        if (!reprocessLast)
                        {
                            using var bitmap = new Bitmap(screenBounds.Width, screenBounds.Height);
                            using (var g = Graphics.FromImage(bitmap)) { g.CopyFromScreen(Point.Empty, Point.Empty, screenBounds.Size); }
                            using var screenMat = OpenCvSharp.Extensions.BitmapConverter.ToMat(bitmap);
                            screenMat.ImWrite(tempPath);
                        }
                        else
                        {
                            if (!File.Exists(tempPath)) return null;
                        }

                        using var titleMat = _imgService.ExtractTitleRegion(tempPath, thresh, scale, invert, tWidth);
                        
                        if (titleMat == null) return null;

                        byte[]? debugBytes = null;
                        if (isSettingsOpen)
                        {
                            debugBytes = titleMat.ToBytes(".png");
                        }

                        string text = _ocrService.PerformOcr(titleMat);
                        return new ScanResult { Text = text, ImageBytes = debugBytes };
                    }
                    catch (Exception ex)
                    { 
                        Console.WriteLine(ex.ToString());
                        return null; 
                    }
                });

                if (result == null)
                {
                    if (!isAuto && !isCalibration && !reprocessLast) UpdateStatus("Nothing found", "❌");
                    return;
                }

                string detectedText = result.Text;

                if (detectedText.Contains("Marchand", StringComparison.OrdinalIgnoreCase) ||
                    detectedText.EndsWith(" Offre", StringComparison.OrdinalIgnoreCase))
                {
                    return;
                }

                if (isSettingsOpen && result.ImageBytes != null)
                {
                    var debugImage = new BitmapImage();
                    using (var mem = new MemoryStream(result.ImageBytes))
                    {
                        mem.Position = 0;
                        debugImage.BeginInit();
                        debugImage.CacheOption = BitmapCacheOption.OnLoad;
                        debugImage.StreamSource = mem;
                        debugImage.EndInit();
                    }
                    
                    var quickCheck = await _apiService.GetItemPriceAsync(detectedText, currentLang);
                    _settingsWindow.UpdatePreview(debugImage, detectedText, quickCheck != null);
                }

                if (string.IsNullOrWhiteSpace(detectedText) || detectedText.Length < 3) return;

                if (detectedText == _lastExtractedText && !isCalibration && !reprocessLast) return;
                _lastExtractedText = detectedText;

                var item = await _apiService.GetItemPriceAsync(detectedText, currentLang);

                if (item != null)
                {
                    if (!_overlay.IsVisible)
                    {
                        _overlay.Left = 50;
                        _overlay.Top = 50;
                    }

                    if (!isAuto && !isCalibration && !reprocessLast) UpdateStatus("Found item!", "✅");
                    
                    if (!_overlay.IsVisible) _overlay.Show();
                    _overlay.UpdateData(detectedText, item);
                }
            }
            catch (Exception)
            {
                UpdateStatus("Error", "⚠️");
            }
            finally
            {
                _isScanning = false;
                if (!isAuto && !isCalibration && !reprocessLast)
                {
                    await Task.Delay(2000);
                    if (!_autoScanTimer.IsEnabled) UpdateStatus("Ready to scan", "🟢");
                    else UpdateStatus("Auto-Scan Active", "🤖");
                }
            }
        }

        private class ScanResult
        {
            public string Text { get; set; } = string.Empty;
            public byte[]? ImageBytes { get; set; }
        }
    }
}