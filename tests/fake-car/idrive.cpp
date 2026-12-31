// A stand-in for iDrive (HmiMain3D): loads the plugin as the car does and offers it BMW's functions under the same
// names, which the compiler makes from these declarations. It proves that names, layouts and calls fit each other;
// it cannot prove that the car's own functions behave the same.
//   HmiMain3D < commands     focus 1 | focus 0 | press ROW | cds NAME JSON | wait MILLISECONDS | quit
#include <dlfcn.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <map>
#include <string>
#include <vector>

static long now() { timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000L + t.tv_nsec / 1000000L; }
static void fail(const char* what) { printf("WRONG: %s\n", what); fflush(stdout); _exit(3); }

namespace bmw {
template <class T> struct BasicString { const T* text; BasicString(const T* from); ~BasicString(); };
template <> BasicString<char>::BasicString(const char* from) : text(strdup(from)) {}
template <> BasicString<char>::~BasicString() { free(const_cast<char*>(text)); }
struct Parcel { bool value; mutable int reads; void readBool(bool& to) const; };
__attribute__((noinline)) void Parcel::readBool(bool& to) const { if (reads++) fail("a parcel is read once"); to = value; }
template <class R, class A, class B, class C, class D> struct Delegate { void* object; R (*stub)(void*, A); };
typedef Delegate<bool, const Parcel&, void, void, void> OnParcel;
typedef Delegate<bool, const BasicString<unsigned short>&, void, void, void> OnValue;
struct Runnable { virtual ~Runnable(); virtual void run(); };
Runnable::~Runnable() {}
void Runnable::run() { fail("the plugin's own function must run"); }
struct IDispatcher { int nothing; };
struct Bundle { int nothing; };
enum RHMIInterfaceVersion { VERSION = 1 };

static std::map<unsigned, OnParcel> actions, states;
static std::map<std::string, OnValue> values;
static std::vector<std::pair<long, Runnable*> > later;
static bool ready = false;

struct PluginApp {
    PluginApp(IDispatcher&, BasicString<char>, unsigned, unsigned, RHMIInterfaceVersion, const Bundle&, const Bundle&);
    virtual ~PluginApp();
#define SLOT(n) virtual void slot##n() { fail("slot " #n); }
    SLOT(2) SLOT(3) SLOT(4) SLOT(5) SLOT(6) SLOT(7) SLOT(8) SLOT(9) SLOT(10) SLOT(11) SLOT(12) SLOT(13) SLOT(14) SLOT(15) SLOT(16) SLOT(17) SLOT(18) SLOT(19) SLOT(20)
    virtual void onError(unsigned, const BasicString<char>&) { fail("onError must be the plugin's"); }
    virtual bool onInit();
    virtual void onFinalize();
    SLOT(24) SLOT(25) SLOT(26) SLOT(27) SLOT(28) SLOT(29) SLOT(30) SLOT(31) SLOT(32) SLOT(33)
    void addHandler(unsigned action, const OnParcel&);
    void addHandler(unsigned state, unsigned kind, const OnParcel&);
    void cdsAddPropertyChangedEventHandler(BasicString<char>&, unsigned, const OnValue&);
    void post(Runnable*, unsigned);
    void triggerEvent(unsigned);
};
PluginApp::PluginApp(IDispatcher& d, BasicString<char> name, unsigned major, unsigned minor, RHMIInterfaceVersion v, const Bundle& p, const Bundle& c) {
    if (d.nothing != 11 || strcmp(name.text, "BmwDashboards") || major != 1 || minor != 0 || v != VERSION || p.nothing != 22 || c.nothing != 33) fail("constructor");
}
PluginApp::~PluginApp() { puts("deleted"); }
bool PluginApp::onInit() { if (actions.empty() || states.empty()) fail("handlers come before onInit"); ready = true; puts("initialised"); return true; }
void PluginApp::onFinalize() { ready = false; puts("finalized"); }
void PluginApp::addHandler(unsigned action, const OnParcel& d) { actions.insert(std::make_pair(action, d)); }
void PluginApp::addHandler(unsigned state, unsigned kind, const OnParcel& d) { if (kind != 1) fail("only focus"); states.insert(std::make_pair(state, d)); }
void PluginApp::cdsAddPropertyChangedEventHandler(BasicString<char>& name, unsigned id, const OnValue& d) {
    if (!ready || id) fail("listening too early");
    printf("listens to %s\n", name.text);
    values.insert(std::make_pair(std::string(name.text), d));
    // the car answers at once, while the plugin is still asking
    static const unsigned short none[] = {'{', '"', 'e', 'r', 'r', 'o', 'r', '"', ':', '4', '0', '1', '}', 0};
    if (std::string(name.text) == "driving.mode") d.stub(d.object, *reinterpret_cast<const BasicString<unsigned short>*>(&(const unsigned short* const&)none));
}
void PluginApp::post(Runnable* what, unsigned milliseconds) { later.push_back(std::make_pair(now() + milliseconds, what)); }
// iDrive opens the page and gives it the focus at once
void PluginApp::triggerEvent(unsigned event) {
    if (!ready || event != 51) fail("only the event that opens our page");
    puts("asked for its page");
    Parcel p = {true, 0};
    states.at(10).stub(states.at(10).object, p);
}
}  // namespace bmw
using namespace bmw;

struct Info { uint16_t major, minor; const char *name, *vendor; uint32_t version; PluginApp* (*create)(IDispatcher&, const char*, const Bundle&, const Bundle&); void (*destroy)(PluginApp*); };

static bool command(PluginApp* app, const std::string& line) {
    char name[64], word[16] = ""; unsigned n = 0;
    if (sscanf(line.c_str(), "cds %63s", name) == 1) {
        std::map<std::string, OnValue>::iterator to = values.find(name);
        if (to == values.end()) { printf("nobody listens to %s\n", name); return true; }
        const std::string text = line.substr(5 + strlen(name));
        std::vector<unsigned short> wide(text.begin(), text.end());
        wide.push_back(0);
        const unsigned short* p = &wide[0];
        to->second.stub(to->second.object, *reinterpret_cast<const BasicString<unsigned short>*>(&p));
    } else if (sscanf(line.c_str(), "%15s %u", word, &n) >= 1 && !strcmp(word, "focus")) {
        Parcel p = {n == 1, 0};
        states.at(10).stub(states.at(10).object, p);
    } else if (!strcmp(word, "press")) {
        Parcel p = {true, 0};
        actions.at(19 + n).stub(actions.at(19 + n).object, p);
    } else if (!strcmp(word, "wait")) {
        usleep(n * 1000);
    } else if (!strcmp(word, "error")) {
        app->onError(n, BasicString<char>("an error"));
    } else {
        return strcmp(word, "quit") != 0;
    }
    return true;
}

int main() {
    setvbuf(stdout, NULL, _IOLBF, 0);
    // what a program started from here must not inherit
    signal(SIGCHLD, SIG_IGN);
    sigset_t block; sigfillset(&block); sigprocmask(SIG_BLOCK, &block, NULL);
    dup2(open("/dev/null", O_RDONLY), 50);

    void* library = dlopen("/opt/hmi/data/ro/Plugins/BmwDashboards/libBmwDashboards.so", RTLD_NOW | RTLD_LOCAL);
    if (!library) fail(dlerror());
    Info* info = static_cast<Info*>(dlsym(library, "pluginAppInfo"));
    if (!info || info->major != 1 || info->minor || info->version != 1) fail("pluginAppInfo");
    IDispatcher dispatcher = {11}; Bundle parameters = {22}, config = {33};
    PluginApp* app = info->create(dispatcher, "BmwDashboards", parameters, config);
    if (!app) { puts("stays away"); return 0; }
    if (info->create(dispatcher, "BmwDashboards", parameters, config)) fail("only one at a time");
    if (!app->onInit()) fail("onInit");

    std::string typed;
    for (bool open = true, go = true; go;) {
        pollfd in = {open ? 0 : -1, POLLIN, 0};
        poll(&in, 1, 20);
        char part[512];
        const ssize_t got = in.revents ? read(0, part, sizeof part) : 0;
        if (in.revents && got <= 0) open = false;
        if (got > 0) typed.append(part, got);
        for (size_t end; go && (end = typed.find('\n')) != std::string::npos; typed.erase(0, end + 1)) go = command(app, typed.substr(0, end));
        for (size_t i = 0; i < later.size();) {
            if (later[i].first > now()) { ++i; continue; }
            Runnable* what = later[i].second;
            later.erase(later.begin() + i);
            what->run();
        }
    }
    app->onFinalize();
    info->destroy(app);
    return 0;
}
