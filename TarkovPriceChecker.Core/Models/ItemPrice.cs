using System.Text.Json.Serialization;

namespace TarkovPriceChecker.Core.Models
{
    public class TarkovApiResponse
    {
        [JsonPropertyName("items")]
        public List<TarkovItem> Items { get; set; } = new();
    }

    public class TarkovItem
    {
        [JsonPropertyName("id")]
        public string Id { get; set; } = string.Empty;

        [JsonPropertyName("name")]
        public string Name { get; set; } = string.Empty;

        [JsonPropertyName("sellFor")]
        public List<ItemPriceSource> SellFor { get; set; } = new();
    }

    public class ItemPriceSource
    {
        [JsonPropertyName("price")]
        public int Price { get; set; }

        [JsonPropertyName("currency")]
        public string Currency { get; set; } = "RUB";

        [JsonPropertyName("source")]
        public string Source { get; set; } = string.Empty; // e.g., "fleaMarket", "therapist"
    }
}
