using System;
using System.Windows;
using System.Windows.Media.Imaging;
using System.Windows.Input;
using System.Windows.Controls;

namespace TarkovPriceChecker.UI
{
    public partial class SettingsWindow : Window
    {
        public event Action? SettingsChanged;
        public event Action<string>? LanguageChanged;
        public event Action<int>? SpeedChanged;
        public event Action? RequestHotkeyChange;
        public event Action<Key>? HotkeyCaptured;

        private bool _isListening = false;

        public SettingsWindow()
        {
            InitializeComponent();
            
            // Initialisation des valeurs
            ThresholdSlider.Value = ProcessingConfig.Threshold;
            ScaleSlider.Value = ProcessingConfig.ScaleFactor;
            WidthSlider.Value = ProcessingConfig.TextWidth;
            InvertCheck.IsChecked = ProcessingConfig.InvertImage;

            // Sélection de la langue actuelle
            foreach (ComboBoxItem item in LangCombo.Items)
            {
                if (item.Tag?.ToString() == ProcessingConfig.Language)
                {
                    LangCombo.SelectedItem = item;
                    break;
                }
            }

            if (LangCombo.SelectedItem == null) LangCombo.SelectedIndex = 1; // Default to English if not found

            // Sélection de la vitesse par défaut (Normal)
            SpeedCombo.SelectedIndex = 1;

            this.PreviewKeyDown += SettingsWindow_PreviewKeyDown;
        }

        private void SettingsWindow_PreviewKeyDown(object sender, KeyEventArgs e)
        {
            if (_isListening)
            {
                e.Handled = true;
                // Ignorer les touches modificatrices seules
                if (e.Key == Key.LeftCtrl || e.Key == Key.RightCtrl || e.Key == Key.LeftAlt || 
                    e.Key == Key.RightAlt || e.Key == Key.LeftShift || e.Key == Key.RightShift || 
                    e.Key == Key.System) return;

                _isListening = false;
                SetListeningMode(false);
                HotkeyCaptured?.Invoke(e.Key);
            }
        }

        public void UpdatePreview(BitmapSource image, string text, bool isMatch)
        {
            Dispatcher.Invoke(() =>
            {
                PreviewImage.Source = image;
                ResultText.Text = string.IsNullOrEmpty(text) ? "<Empty>" : text;
                MatchStatus.Text = isMatch ? "✅ Match" : "❌ No Match";
                MatchStatus.Foreground = isMatch ? System.Windows.Media.Brushes.LightGreen : System.Windows.Media.Brushes.Tomato;
            });
        }

        public void UpdateHotkeyText(string hotkeyText)
        {
            Dispatcher.Invoke(() =>
            {
                HotkeyBtn.Content = $"[ {hotkeyText} ]";
                HotkeyBtn.Background = System.Windows.Media.Brushes.Transparent;
            });
        }

        public void SetListeningMode(bool isListening)
        {
            Dispatcher.Invoke(() =>
            {
                _isListening = isListening;
                if (isListening)
                {
                    HotkeyBtn.Content = "Press any key...";
                    HotkeyBtn.Background = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromRgb(80, 0, 0));
                }
                else
                {
                    HotkeyBtn.Background = System.Windows.Media.Brushes.Transparent;
                }
            });
        }

        private void LangCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!IsLoaded) return;
            if (LangCombo.SelectedItem is ComboBoxItem item && item.Tag is string lang)
            {
                ProcessingConfig.Language = lang;
                LanguageChanged?.Invoke(lang);
            }
        }

        private void SpeedCombo_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!IsLoaded) return;
            if (SpeedCombo.SelectedItem is ComboBoxItem item && int.TryParse(item.Tag?.ToString(), out int ms))
            {
                SpeedChanged?.Invoke(ms);
            }
        }

        private void ChangeHotkey_Click(object sender, RoutedEventArgs e)
        {
            RequestHotkeyChange?.Invoke();
        }

        private void Slider_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e) => UpdateConfig();
        private void Slider_ValueChanged(object sender, RoutedEventArgs e) => UpdateConfig();

        private void UpdateConfig()
        {
            if (!IsLoaded) return;

            ProcessingConfig.Threshold = ThresholdSlider.Value;
            ProcessingConfig.ScaleFactor = ScaleSlider.Value;
            ProcessingConfig.TextWidth = (int)WidthSlider.Value;
            ProcessingConfig.InvertImage = InvertCheck.IsChecked == true;

            SettingsChanged?.Invoke();
        }

        private void Apply_Click(object sender, RoutedEventArgs e) => this.Hide();
        private void Close_Click(object sender, RoutedEventArgs e) => this.Hide();
        private void Window_MouseLeftButtonDown(object sender, MouseButtonEventArgs e) => this.DragMove();
    }
}