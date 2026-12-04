package lab.esaaraujo.reborn338;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * Hybrid shell (v1): the published Reborn 338 web app inside a fullscreen
 * WebView. No native audio engine yet — the web app plays its own sound
 * (AudioWorklet) through the WebView, so JavaScript and media autoplay are
 * on. Double-tap focus mode is the web app's own touch handling; the
 * WebView passes touches through untouched.
 *
 * <p>The URL forces {@code ?skin=modern}: the code default is Modern, but a
 * saved theme or a {@code ?skin=classic} URL can leave the classic skin
 * active; the APK always opens the modern skin.
 *
 * <p>Two variants share this one activity, told apart by the package name
 * (build-apk.sh): the online APK ({@code lab.esaaraujo.reborn338}) loads the
 * live site, always current, and needs internet; the offline APK
 * ({@code lab.esaaraujo.reborn338.offline}, "Reborn 338 Offline") loads the
 * web app embedded in its assets
 * ({@code file:///android_asset/web/index.html}), so it opens without
 * internet — but its app is frozen at the build: a web deploy does not
 * reach it, only a new APK does. The offline page reads its files with
 * fetch, which the WebView only allows from file:// with file access from
 * file URLs and universal access from file URLs on.
 *
 * <p>If the system WebView cannot start (missing or disabled on the phone),
 * the app used to crash on launch with no message. Now it shows a fallback
 * screen with the cause and a button to open the app in the browser.
 */
public class MainActivity extends Activity {

    private static final String APP_URL =
            "https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern";

    // The offline variant's page: the web build embedded in the APK's assets
    // (build-apk.sh offline). The query string survives on a file:// URL:
    // the page reads ?skin=modern from location.search as usual.
    private static final String OFFLINE_URL =
            "file:///android_asset/web/index.html?skin=modern";

    private WebView webView;

    // The offline variant is the same activity under another package
    // (lab.esaaraujo.reborn338.offline): one APK source, two apps that can
    // sit side by side on the phone.
    private boolean isOffline() {
        return getPackageName().endsWith(".offline");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        final boolean offline = isOffline();

        try {
            webView = new WebView(this);
            setContentView(webView);
            // A DecorView só existe depois do setContentView: chamar
            // hideSystemBars antes disso derruba o app com NPE em
            // PhoneWindow.getInsetsController (crash da v1.0.1).
            hideSystemBars();

            WebSettings settings = webView.getSettings();
            settings.setJavaScriptEnabled(true);
            settings.setDomStorageEnabled(true);
            settings.setDatabaseEnabled(true);
            // The app starts its AudioContext from a tap; no gesture gate so
            // playback works after the first interaction.
            settings.setMediaPlaybackRequiresUserGesture(false);
            if (offline) {
                // The embedded page reads its files (wasm, index.json) with
                // fetch from file://: without these the WebView answers
                // every local read with a network error.
                settings.setAllowFileAccess(true);
                settings.setAllowFileAccessFromFileURLs(true);
                settings.setAllowUniversalAccessFromFileURLs(true);
            } else {
                settings.setAllowFileAccess(false);
            }
            settings.setAllowContentAccess(false);
            settings.setCacheMode(WebSettings.LOAD_DEFAULT);

            webView.setWebViewClient(new WebViewClient() {
                @Override
                public void onReceivedError(WebView view, WebResourceRequest request,
                        WebResourceError error) {
                    if (request.isForMainFrame()) {
                        if (offline) {
                            showFallback("Não consegui carregar o app embutido ("
                                    + error.getDescription()
                                    + "). Reinstale o APK.");
                        } else {
                            showFallback("Não consegui carregar o app ("
                                    + error.getDescription()
                                    + "). Verifique a internet e toque em tentar de novo.");
                        }
                    }
                }
            });
            webView.setWebChromeClient(new WebChromeClient());

            if (savedInstanceState == null) {
                webView.loadUrl(offline ? OFFLINE_URL : APP_URL);
            } else {
                webView.restoreState(savedInstanceState);
            }
        } catch (Exception e) {
            showFallback("Não consegui abrir o WebView do sistema ("
                    + e.getMessage()
                    + "). Atualize o Android System WebView na Play Store e tente de novo.");
        }
    }

    /** Fallback screen: the cause, a button to open the app in the browser, retry. */
    private void showFallback(String message) {
        TextView text = new TextView(this);
        text.setText("Reborn 338\n\n" + message);
        text.setTextSize(18);
        text.setPadding(48, 48, 48, 48);

        Button browserButton = new Button(this);
        browserButton.setText("Abrir no navegador");
        browserButton.setOnClickListener(v -> {
            Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(APP_URL));
            startActivity(intent);
        });

        Button retryButton = new Button(this);
        retryButton.setText("Tentar de novo");
        retryButton.setOnClickListener(v -> recreate());

        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setPadding(48, 48, 48, 48);
        layout.addView(text);
        layout.addView(browserButton);
        layout.addView(retryButton);
        setContentView(layout);
        hideSystemBars();
    }

    private void hideSystemBars() {
        // Sem DecorView não há o que esconder — sem essa guarda o
        // getInsetsController() derruba o app com NPE.
        if (getWindow().peekDecorView() == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                controller.hide(WindowInsets.Type.systemBars());
                controller.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION);
        }
    }

    @Override
    protected void onSaveInstanceState(Bundle outState) {
        super.onSaveInstanceState(outState);
        if (webView != null) {
            webView.saveState(outState);
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (webView != null) {
            webView.onPause();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (webView != null) {
            webView.onResume();
        }
    }

    @Override
    protected void onDestroy() {
        if (webView != null) {
            webView.destroy();
        }
        super.onDestroy();
    }

    @Override
    public void onBackPressed() {
        if (webView != null && webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }
}
