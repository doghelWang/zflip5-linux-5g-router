/* Loaded into ModemManager on the Flip 5 (LD_PRELOAD): removes waits that this phone does not need. The package itself stays untouched.
 * 1. "carrier config": the modem never answers this question, ModemManager waits 5 s for it -> answer "not supported" at once.
 *    Same for the GPS helper data question (10 s); flip5-gps does not use it.
 * 2. waiting for more modem ports to appear (made for USB sticks): both ports are there before ModemManager starts.
 * gcc -O2 -shared -fPIC mm-fast.c -o mm-fast.so $(pkg-config --cflags --libs gio-2.0 qmi-glib) -ldl */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <libqmi-glib.h>
void qmi_client_pdc_get_selected_config(QmiClientPdc *self, QmiMessagePdcGetSelectedConfigInput *in, guint t, GCancellable *c, GAsyncReadyCallback cb, gpointer u)
{
	g_task_report_new_error(self, cb, u, NULL, QMI_CORE_ERROR, QMI_CORE_ERROR_UNSUPPORTED, "skipped by mm-fast");
}
void qmi_client_pdc_list_configs(QmiClientPdc *self, QmiMessagePdcListConfigsInput *in, guint t, GCancellable *c, GAsyncReadyCallback cb, gpointer u)
{
	g_task_report_new_error(self, cb, u, NULL, QMI_CORE_ERROR, QMI_CORE_ERROR_UNSUPPORTED, "skipped by mm-fast");
}
void qmi_client_loc_get_predicted_orbits_data_source(QmiClientLoc *self, gpointer unused, guint t, GCancellable *c, GAsyncReadyCallback cb, gpointer u)
{
	g_task_report_new_error(self, cb, u, NULL, QMI_CORE_ERROR, QMI_CORE_ERROR_UNSUPPORTED, "skipped by mm-fast");
}
guint g_timeout_add(guint ms, GSourceFunc f, gpointer d)
{
	static guint (*real)(guint, GSourceFunc, gpointer); static gint64 t0;
	if (!real) { real = dlsym(RTLD_NEXT, "g_timeout_add"); t0 = g_get_monotonic_time(); }
	if (g_get_monotonic_time() - t0 < 5 * G_USEC_PER_SEC) {
		if (g_getenv("MM_FAST_LOG")) g_printerr("mm-fast: timer %u ms\n", ms);
		if (ms == 2000 || ms == 1500) ms = 400; else if (ms == 4000 || ms == 2500) ms = 900;
	}
	return real(ms, f, d);
}
