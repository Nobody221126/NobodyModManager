using System;
using System.Collections.Generic;
using System.Linq;
using BepInEx;
using BepInEx.Configuration;
using BepInEx.Logging;
using BepInEx.Unity.IL2CPP;
using Il2CppInterop.Runtime;
using Il2CppInterop.Runtime.Attributes;
using UnityEngine;
using UnityEngine.Events;
using UnityEngine.UI;
using Object = UnityEngine.Object;

namespace NobodyModManager;

[BepInPlugin("com.nobodymodmanager", "Nobody Mod Manager", "0.1.0")]
public sealed class Plugin : BasePlugin
{
    internal static ManualLogSource Logger = null!;
    public override void Load()
    {
        Logger = Log;
        AddComponent<ModsUi>();
        Log.LogInfo("Mods UI loaded; waiting for title menu.");
    }
}

public sealed class ModsUi : MonoBehaviour
{
    private const string Marker = "NobodyModManager.TitleButton";
    private GameObject? _button;
    private GameObject? _dialog;
    private MenuPanel? _menu;
    private float _nextScan;
    private int _page;
    private string? _warning;
    private string? _saveError;
    private readonly List<Action> _callbacks = new();
    private sealed record Row(string Text, ConfigEntryBase? Entry = null, string Policy = "");

    public ModsUi(IntPtr pointer) : base(pointer) { }

    public void Update()
    {
        try
        {
            if (_dialog != null && Input.GetKeyDown(KeyCode.Escape)) Close();
            if (Time.unscaledTime < _nextScan) return;
            _nextScan = Time.unscaledTime + 0.5f;
            if (_menu != null && _menu.gameObject.activeInHierarchy && _button != null) return;
            Close();
            if (_button != null) Object.Destroy(_button);
            _button = null;
            _menu = null;
            foreach (var obj in Object.FindObjectsOfType(Il2CppType.Of<MenuPanel>()))
            {
                var menu = new MenuPanel(obj.Pointer);
                if (!menu.gameObject.activeInHierarchy || menu.setBtn == null) continue;
                var canvas = menu.setBtn.GetComponentInParent(Il2CppType.Of<Canvas>());
                if (canvas == null) continue;
                _menu = menu;
                _button = MakeButton(canvas.transform, Marker, "Mods", new Vector2(1, 1), new Vector2(-95, -40), new Vector2(150, 48), Open);
                Plugin.Logger.LogInfo("Mods button attached to title menu canvas.");
                break;
            }
        }
        catch (Exception ex) { Warn(ex); }
    }

    public void OnDestroy()
    {
        Close();
        if (_button != null) Object.Destroy(_button);
    }

    [HideFromIl2Cpp]
    private void Open()
    {
        try
        {
            if (_button == null || _dialog != null) return;
            _page = 0;
            _saveError = null;
            Draw();
            Plugin.Logger.LogInfo("Mods menu opened.");
        }
        catch (Exception ex) { Warn(ex); Close(); }
    }

    [HideFromIl2Cpp]
    private List<Row> GetRows()
    {
        var rows = new List<Row>();
        foreach (var info in IL2CPPChainloader.Instance.Plugins.Values.OrderBy(p => p.Metadata.Name))
        {
            rows.Add(new Row($"{info.Metadata.Name}  v{info.Metadata.Version}  ({info.Metadata.GUID})"));
            if (info.Instance is not BasePlugin plugin) continue;
            foreach (var pair in plugin.Config.OrderBy(p => p.Key.Section).ThenBy(p => p.Key.Key))
            {
                var entry = pair.Value;
                var tags = entry.Description.Tags;
                string policy = tags.Any(t => t is string s && s == "RequiresRestart") ? "RequiresRestart" :
                    tags.Any(t => t is string s && s == "LiveSafe") ? "LiveSafe" : "ReadOnly";
                string label = string.IsNullOrWhiteSpace(entry.Description.Description)
                    ? $"{pair.Key.Section} / {pair.Key.Key}"
                    : entry.Description.Description.Trim();
                rows.Add(new Row(label, entry, policy));
            }
        }
        return rows;
    }

    [HideFromIl2Cpp]
    private void Draw()
    {
        if (_button == null) return;
        if (_dialog != null) Object.Destroy(_dialog);
        _callbacks.Clear();
        var rows = GetRows();
        const int count = 7;
        int pages = Math.Max(1, (rows.Count + count - 1) / count);
        _page = Math.Clamp(_page, 0, pages - 1);
        _dialog = CreateRect(_button.transform.parent, "NobodyModManager.Dialog", new Vector2(.5f, .5f), Vector2.zero, new Vector2(850, 540));
        var bg = AddImage(_dialog, new Color(.07f, .09f, .13f, .98f));
        bg.raycastTarget = true;
        MakeText(_dialog.transform, "Title", "Loaded Mods", new Vector2(.5f, 1), new Vector2(0, -35), new Vector2(700, 50), 26, TextAnchor.MiddleCenter);
        MakeButton(_dialog.transform, "Close", "Close", new Vector2(1, 1), new Vector2(-55, -35), new Vector2(90, 42), Close);
        for (int i = 0; i < count && _page * count + i < rows.Count; i++)
        {
            Row row = rows[_page * count + i];
            float y = -92 - i * 54;
            if (row.Entry == null)
            {
                MakeText(_dialog.transform, "Plugin", row.Text, new Vector2(.5f, 1), new Vector2(0, y), new Vector2(790, 48), 19, TextAnchor.MiddleLeft);
                continue;
            }
            var entry = row.Entry;
            string value = entry.SettingType == typeof(bool) ? ((bool)entry.BoxedValue ? "[x] ON" : "[ ] OFF") : entry.GetSerializedValue();
            string suffix = row.Policy == "RequiresRestart" ? " (restart required)" : row.Policy == "LiveSafe" ? " (live)" : " (read only)";
            MakeText(_dialog.transform, "Option", "    " + row.Text + suffix, new Vector2(.5f, 1), new Vector2(-80, y), new Vector2(625, 48), 17, TextAnchor.MiddleLeft);
            if (entry.SettingType == typeof(bool) && row.Policy != "ReadOnly")
                MakeButton(_dialog.transform, "Toggle", value, new Vector2(1, 1), new Vector2(-82, y), new Vector2(135, 42), () => Toggle(entry));
            else
                MakeText(_dialog.transform, "Value", value, new Vector2(1, 1), new Vector2(-82, y), new Vector2(135, 42), 16, TextAnchor.MiddleCenter);
        }
        MakeButton(_dialog.transform, "Previous", "< Previous", new Vector2(0, 0), new Vector2(85, 35), new Vector2(140, 40), () => { _page--; Draw(); });
        MakeText(_dialog.transform, "Page", _saveError ?? $"{_page + 1} / {pages}", new Vector2(.5f, 0), new Vector2(0, 35), new Vector2(500, 40), _saveError == null ? 18 : 15, TextAnchor.MiddleCenter);
        MakeButton(_dialog.transform, "Next", "Next >", new Vector2(1, 0), new Vector2(-85, 35), new Vector2(140, 40), () => { _page++; Draw(); });
    }

    [HideFromIl2Cpp]
    private void Toggle(ConfigEntryBase entry)
    {
        try
        {
            entry.BoxedValue = !(bool)entry.BoxedValue;
            entry.ConfigFile.Save();
            _saveError = null;
            Plugin.Logger.LogInfo($"Changed {entry.Definition.Section}/{entry.Definition.Key} to {entry.BoxedValue}.");
        }
        catch (Exception ex)
        {
            Warn(ex);
            _saveError = "Could not save setting. It may not persist; check the log.";
        }
        try { Draw(); } catch (Exception drawError) { Warn(drawError); }
    }

    [HideFromIl2Cpp]
    private void Close()
    {
        if (_dialog != null) { _dialog.SetActive(false); Object.Destroy(_dialog); }
        _dialog = null;
        _callbacks.Clear();
    }

    [HideFromIl2Cpp]
    private GameObject MakeButton(Transform parent, string name, string title, Vector2 anchor, Vector2 pos, Vector2 size, Action action)
    {
        GameObject go = CreateRect(parent, name, anchor, pos, size);
        Image image = AddImage(go, new Color(.18f, .28f, .38f, 1));
        Button button = new(go.AddComponent(Il2CppType.Of<Button>()).Pointer);
        button.targetGraphic = image;
        _callbacks.Add(action);
        button.onClick.AddListener((UnityAction)action);
        MakeText(go.transform, "Label", title, new Vector2(.5f, .5f), Vector2.zero, size, 18, TextAnchor.MiddleCenter);
        return go;
    }

    [HideFromIl2Cpp]
    private static GameObject CreateRect(Transform parent, string name, Vector2 anchor, Vector2 position, Vector2 size)
    {
        GameObject go = new(name, new[] { Il2CppType.Of<RectTransform>() });
        go.layer = parent.gameObject.layer;
        go.transform.SetParent(parent, false);
        RectTransform rect = new(go.GetComponent(Il2CppType.Of<RectTransform>()).Pointer);
        rect.anchorMin = rect.anchorMax = rect.pivot = anchor;
        rect.anchoredPosition = position;
        rect.sizeDelta = size;
        return go;
    }

    [HideFromIl2Cpp]
    private static Image AddImage(GameObject go, Color color)
    {
        go.AddComponent(Il2CppType.Of<CanvasRenderer>());
        Image image = new(go.AddComponent(Il2CppType.Of<Image>()).Pointer);
        image.color = color;
        return image;
    }

    [HideFromIl2Cpp]
    private static void MakeText(Transform parent, string name, string value, Vector2 anchor, Vector2 position, Vector2 size, int fontSize, TextAnchor alignment)
    {
        GameObject go = CreateRect(parent, name, anchor, position, size);
        go.AddComponent(Il2CppType.Of<CanvasRenderer>());
        Text text = new(go.AddComponent(Il2CppType.Of<Text>()).Pointer);
        var font = Resources.GetBuiltinResource(Il2CppType.Of<Font>(), "Arial.ttf");
        if (font != null) text.font = new Font(font.Pointer);
        text.fontSize = fontSize;
        text.alignment = alignment;
        text.color = Color.white;
        text.raycastTarget = false;
        text.text = value;
    }

    [HideFromIl2Cpp]
    private void Warn(Exception ex)
    {
        string message = $"Mods UI: {ex.GetType().Name}: {ex.Message}";
        if (_warning == message) return;
        _warning = message;
        Plugin.Logger.LogWarning(message);
    }
}
