using System;
using System.IO;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media.Imaging;
using System.Linq;
using TarkovPriceChecker.Core.Models;

namespace TarkovPriceChecker.UI
{
    public partial class OverlayWindow : Window
    {
        public OverlayWindow()
        {
            InitializeComponent();
        }

        public void ShowLoading(string itemName)
        {
             Dispatcher.Invoke(() =>
            {
                ItemNameText.Text = itemName;
                TraderNameText.Text = "Loading...";
                TraderPriceText.Text = "...";
                FleaPriceText.Text = "...";
                TraderImage.Source = null;
                FleaImage.Source = null;
                
                if (!this.IsVisible) this.Show();
            });
        }

        public void UpdateData(string searchedText, TarkovItem? item)
        {
            Dispatcher.Invoke(() =>
            {
                if (item == null)
                {
                    ItemNameText.Text = $"Not Found: '{searchedText}'";
                    TraderNameText.Text = "N/A";
                    TraderPriceText.Text = "-";
                    FleaPriceText.Text = "-";
                    TraderImage.Source = null;
                    FleaImage.Source = null;
                }
                else
                {
                    ItemNameText.Text = item.Name;

                    // Trader
                    var bestTrader = item.SellFor
                        .Where(x => x.Source != "fleaMarket")
                        .OrderByDescending(x => x.Price)
                        .FirstOrDefault();

                    if (bestTrader != null)
                    {
                        TraderNameText.Text = Capitalize(bestTrader.Source);
                        TraderPriceText.Text = FormatPrice(bestTrader.Price, bestTrader.Currency);
                        TraderImage.Source = GetImageSource(bestTrader.Source);
                    }
                    else
                    {
                        TraderNameText.Text = "No Trader";
                        TraderPriceText.Text = "-";
                        TraderImage.Source = null;
                    }

                    // Flea
                    var flea = item.SellFor.FirstOrDefault(x => x.Source == "fleaMarket");
                    
                    // On affiche toujours l'image du Flea si elle existe
                    FleaImage.Source = GetImageSource("Flea");

                    if (flea != null)
                    {
                        FleaPriceText.Text = FormatPrice(flea.Price, flea.Currency);
                    }
                    else
                    {
                        FleaPriceText.Text = "Non disponible";
                    }
                }
            });
        }

        private BitmapSource? GetImageSource(string name)
        {
            try
            {
                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string formattedName = Capitalize(name.ToLower());
                
                // Chemins possibles (ajour du support pour le tiret '-')
                string[] paths = {
                    Path.Combine(baseDir, "images", $"{formattedName}_Portrait.webp"), // Underscore
                    Path.Combine(baseDir, "images", $"{formattedName}-Portrait.webp"), // Tiret (Flea-Portrait.webp)
                    Path.Combine(baseDir, "images", $"{name.ToLower()}_portrait.webp"),
                    Path.Combine(baseDir, "images", $"{name.ToLower()}-portrait.webp"),
                    Path.Combine(baseDir, "images", $"{name.ToLower()}.webp"),
                    Path.Combine(baseDir, "images", $"{name.ToLower()}.png")
                };

                foreach (var path in paths)
                {
                    if (File.Exists(path))
                    {
                        using var mat = OpenCvSharp.Cv2.ImRead(path, OpenCvSharp.ImreadModes.Color);
                        if (!mat.Empty())
                            return OpenCvSharp.WpfExtensions.BitmapSourceConverter.ToBitmapSource(mat);
                    }
                }
            }
            catch { }
            return null;
        }

        private string FormatPrice(int price, string currency)
        {
            string symbol = currency == "RUB" ? "₽" : (currency == "USD" ? "$" : "€");
            return $"{price:N0} {symbol}";
        }

        private string Capitalize(string s)
        {
            if (string.IsNullOrEmpty(s)) return s;
            return char.ToUpper(s[0]) + s.Substring(1);
        }

        private void Window_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            this.DragMove();
        }

        private void CloseButton_Click(object sender, RoutedEventArgs e)
        {
            this.Hide();
        }
    }
}