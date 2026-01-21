using GraphQL;
using GraphQL.Client.Http;
using GraphQL.Client.Serializer.SystemTextJson;
using TarkovPriceChecker.Core.Models;

namespace TarkovPriceChecker.Core.Services
{
    public class TarkovDevService : IDisposable
    {
        private readonly GraphQLHttpClient _client;

        public TarkovDevService()
        {
            var options = new GraphQLHttpClientOptions
            {
                EndPoint = new Uri("https://api.tarkov.dev/graphql")
            };

            _client = new GraphQLHttpClient(options, new SystemTextJsonSerializer());
        }

        private List<TarkovItem> _cachedItems = new();
        private bool _isCacheLoaded = false;

        public async Task LoadCacheAsync(string lang = "fr")
        {
            _cachedItems.Clear(); // Nettoyage avant rechargement
            _isCacheLoaded = false;
            
            var query = new GraphQLRequest
            {
                Query = $@"
                query GetAllItems {{
                    items(lang: {lang}) {{
                        id
                        name
                        sellFor {{
                            price
                            currency
                            source
                        }}
                    }}
                }}"
            };

            try
            {
                var response = await _client.SendQueryAsync<TarkovApiResponse>(query);
                if (response.Data?.Items != null)
                {
                    _cachedItems = response.Data.Items;
                    _isCacheLoaded = true;
                    Console.WriteLine($"[Cache] Loaded {_cachedItems.Count} items in '{lang}'.");
                }
            }
            catch (Exception ex)
            {
                Console.WriteLine($"[API Error] Failed to load cache: {ex.Message}");
            }
        }

        public async Task<TarkovItem?> GetItemPriceAsync(string itemName, string lang = "fr")
        {
            var cleanName = itemName.Trim();
            if (string.IsNullOrEmpty(cleanName)) return null;

            // 1. Chercher dans le cache local (RAPIDE)
            if (_isCacheLoaded)
            {
                // A. Recherche exacte
                var exactMatch = _cachedItems.FirstOrDefault(i => string.Equals(i.Name, cleanName, StringComparison.OrdinalIgnoreCase));
                if (exactMatch != null) return exactMatch;

                // B. Recherche partielle (Contains)
                var partialMatch = _cachedItems.FirstOrDefault(i => i.Name.Contains(cleanName, StringComparison.OrdinalIgnoreCase) || cleanName.Contains(i.Name, StringComparison.OrdinalIgnoreCase));
                if (partialMatch != null) return partialMatch;
                
                // C. Recherche Floue (Fuzzy Logic)
                // On cherche l'item qui a la plus petite distance d'édition avec le texte scanné
                // On filtre d'abord grossièrement pour la perf (longueur similaire)
                var bestMatch = _cachedItems
                    .Where(i => Math.Abs(i.Name.Length - cleanName.Length) <= 5) // Optimisation
                    .Select(i => new { Item = i, Distance = ComputeLevenshteinDistance(cleanName.ToLower(), i.Name.ToLower()) })
                    .OrderBy(x => x.Distance)
                    .FirstOrDefault();

                // On accepte le match si la différence est faible (ex: moins de 4 modifs)
                if (bestMatch != null && bestMatch.Distance <= 4)
                {
                    Console.WriteLine($"[Fuzzy Match] '{cleanName}' -> '{bestMatch.Item.Name}' (Dist: {bestMatch.Distance})");
                    return bestMatch.Item;
                }

                return null;
            }

            // 2. Fallback API (LENT) - Si le cache n'est pas chargé
            // ... (Reste inchangé)
            var query = new GraphQLRequest
            {
                Query = $@"
                query GetItem($name: String!) {{
                    items(name: $name, lang: {lang}, limit: 1) {{
                        id
                        name
                        sellFor {{
                            price
                            currency
                            source
                        }}
                    }}
                }}",
                Variables = new { name = cleanName }
            };

            try
            {
                var response = await _client.SendQueryAsync<TarkovApiResponse>(query);
                return response.Data.Items.FirstOrDefault();
            }
            catch (Exception ex)
            {
                Console.WriteLine($"[API Error] Failed to fetch data: {ex.Message}");
                return null;
            }
        }

        // Algorithme standard de Levenshtein (Distance entre deux chaines)
        private int ComputeLevenshteinDistance(string s, string t)
        {
            int n = s.Length;
            int m = t.Length;
            int[,] d = new int[n + 1, m + 1];

            if (n == 0) return m;
            if (m == 0) return n;

            for (int i = 0; i <= n; d[i, 0] = i++) { }
            for (int j = 0; j <= m; d[0, j] = j++) { }

            for (int i = 1; i <= n; i++)
            {
                for (int j = 1; j <= m; j++)
                {
                    int cost = (t[j - 1] == s[i - 1]) ? 0 : 1;
                    d[i, j] = Math.Min(
                        Math.Min(d[i - 1, j] + 1, d[i, j - 1] + 1),
                        d[i - 1, j - 1] + cost);
                }
            }
            return d[n, m];
        }

        public void Dispose()
        {
            _client.Dispose();
        }
    }
}
