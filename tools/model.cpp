#include <windows.h>
#include <cstdio>
// Small adapter for the Assimp C API. Paths are temporary ASCII basenames.
int main(int argc,char** argv) {
    if(argc!=5) return 1;
    HMODULE lib=LoadLibraryExW(L"assimp-vc145-mt.dll",nullptr,LOAD_LIBRARY_SEARCH_APPLICATION_DIR|LOAD_LIBRARY_SEARCH_SYSTEM32);
    if(!lib) return 2;
    auto load=(const void* (*)(const char*,unsigned))GetProcAddress(lib,"aiImportFile");
    auto save=(int (*)(const void*,const char*,const char*,unsigned))GetProcAddress(lib,"aiExportScene");
    auto release=(void (*)(const void*))GetProcAddress(lib,"aiReleaseImport");
    if(!load||!save||!release) return 3;
    auto scene=load(argv[2],8);
    if(!scene) return 4;
    int result=save(scene,argv[4]+2,argv[3],0);
    release(scene);
    return result;
}
