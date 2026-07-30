/**
 * test_ffi.c — C test harness for vban-ffi cdylib.
 *
 * Compile (Windows):
 *   cl.exe test_ffi.c /Fe:test_ffi.exe
 *
 * Compile (Linux/macOS):
 *   cc test_ffi.c -L../../target/release -lvoicemeeterremote -o test_ffi
 *
 * Run with a Voicemeeter instance running:
 *   ./test_ffi
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <windows.h>
#define DLL_IMPORT __declspec(dllimport)
typedef int (__stdcall *LoginFn)();
typedef int (__stdcall *LogoutFn)();
typedef int (__stdcall *SetParamFn)(const char*, float);
typedef int (__stdcall *GetParamFn)(const char*, float*);
typedef int (__stdcall *IsDirtyFn)();
typedef int (__stdcall *GetTypeFn)(int*);
typedef int (__stdcall *RunVmFn)(const char*, unsigned short);
typedef int (__stdcall *SendMidiFn)(const unsigned char*, int);
typedef int (__stdcall *GetLevelFn)(int, int, float*);
#else
#include <dlfcn.h>
#define DLL_IMPORT
typedef int (*LoginFn)();
typedef int (*LogoutFn)();
typedef int (*SetParamFn)(const char*, float);
typedef int (*GetParamFn)(const char*, float*);
typedef int (*IsDirtyFn)();
typedef int (*GetTypeFn)(int*);
typedef int (*RunVmFn)(const char*, unsigned short);
typedef int (*SendMidiFn)(const unsigned char*, int);
typedef int (*GetLevelFn)(int, int, float*);
#endif

static int test_count = 0;
static int pass_count = 0;

#define TEST(name, expr) do { \
    test_count++; \
    int ok = (expr); \
    printf("  %s: %s\n", ok ? "PASS" : "FAIL", name); \
    if (ok) pass_count++; else failures++; \
} while(0)

int main() {
    printf("VBAN FFI C Test Harness\n");
    printf("=======================\n\n");

#ifdef _WIN32
    HMODULE lib = LoadLibraryA("VoicemeeterRemote64.dll");
    if (!lib) {
        lib = LoadLibraryA("target/release/vban_ffi.dll");
    }
    if (!lib) {
        printf("FAIL: Cannot load DLL\n");
        return 1;
    }

    LoginFn login = (LoginFn)GetProcAddress(lib, "VBVMR_Login");
    LogoutFn logout = (LogoutFn)GetProcAddress(lib, "VBVMR_Logout");
    SetParamFn set_param = (SetParamFn)GetProcAddress(lib, "VBVMR_SetParameterFloat");
    GetParamFn get_param = (GetParamFn)GetProcAddress(lib, "VBVMR_GetParameterFloat");
    IsDirtyFn is_dirty = (IsDirtyFn)GetProcAddress(lib, "VBVMR_IsParametersDirty");
    GetTypeFn get_type = (GetTypeFn)GetProcAddress(lib, "VBVMR_GetVoicemeeterType");
    RunVmFn run_vm = (RunVmFn)GetProcAddress(lib, "VBVMR_RunVoicemeeter");
    SendMidiFn send_midi = (SendMidiFn)GetProcAddress(lib, "VBVMR_SendMidiMessage");
    GetLevelFn get_level = (GetLevelFn)GetProcAddress(lib, "VBVMR_GetLevel");
#else
    void* lib = dlopen("libvoicemeeterremote.so", RTLD_LAZY);
    if (!lib) {
        lib = dlopen("target/release/libvoicemeeterremote.so", RTLD_LAZY);
    }
    if (!lib) {
        printf("FAIL: Cannot load shared library\n");
        return 1;
    }

    LoginFn login = (LoginFn)dlsym(lib, "VBVMR_Login");
    LogoutFn logout = (LogoutFn)dlsym(lib, "VBVMR_Logout");
    SetParamFn set_param = (SetParamFn)dlsym(lib, "VBVMR_SetParameterFloat");
    GetParamFn get_param = (GetParamFn)dlsym(lib, "VBVMR_GetParameterFloat");
    IsDirtyFn is_dirty = (IsDirtyFn)dlsym(lib, "VBVMR_IsParametersDirty");
    GetTypeFn get_type = (GetTypeFn)dlsym(lib, "VBVMR_GetVoicemeeterType");
    RunVmFn run_vm = (RunVmFn)dlsym(lib, "VBVMR_RunVoicemeeter");
    SendMidiFn send_midi = (SendMidiFn)dlsym(lib, "VBVMR_SendMidiMessage");
    GetLevelFn get_level = (GetLevelFn)dlsym(lib, "VBVMR_GetLevel");
#endif

    if (!login || !logout || !set_param || !get_param) {
        printf("FAIL: Missing required symbols\n");
        return 1;
    }
    printf("[OK] All required symbols loaded\n\n");

    // --- Test 1: Logout without login ---
    printf("Test 1: Logout without login\n");
    int rc = logout();
    TEST("returns error", rc != 0);

    // --- Test 2: Login with no server ---
    printf("\nTest 2: Login (no Voicemeeter expected)\n");
    rc = login();
    TEST("returns error (or 0 if VM running)", rc <= 0);

    // --- Test 3: SetParam with null ---
    printf("\nTest 3: SetParameterFloat null param\n");
    rc = set_param(NULL, 1.0f);
    TEST("returns -1", rc == -1);

    // --- Test 4: RunVoicemeeter ---
    printf("\nTest 4: RunVoicemeeter (may fail gracefully)\n");
    rc = run_vm(NULL, 0);
    TEST("handles null gracefully", rc != 0);

    // --- Test 5: GetVoicemeeterType ---
    printf("\nTest 5: GetVoicemeeterType\n");
    int vm_type = 0;
    rc = get_type(&vm_type);
    TEST("returns non-zero without connection or 0 if connected", rc <= 0);

    // --- Test 6: IsParametersDirty ---
    printf("\nTest 6: IsParametersDirty\n");
    rc = is_dirty();
    TEST("returns 0 or negative", rc <= 0);

    // --- Test 7: MIDI send ---
    printf("\nTest 7: MIDI send null\n");
    rc = send_midi(NULL, 3);
    TEST("null buffer returns -1", rc == -1);

    // --- Test 8: GetLevel ---
    printf("\nTest 8: GetLevel without connection\n");
    float level = 0.0f;
    rc = get_level(0, 0, &level);
    TEST("returns non-zero without connection", rc != 0);

    // --- Summary ---
    printf("\n=======================\n");
    printf("Results: %d/%d passed\n", pass_count, test_count);

#ifdef _WIN32
    FreeLibrary(lib);
#else
    dlclose(lib);
#endif

    return pass_count == test_count ? 0 : 1;
}
