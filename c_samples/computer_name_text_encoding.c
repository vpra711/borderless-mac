#include <CoreFoundation/CFString.h>
#include <SystemConfiguration/SCDynamicStoreCopySpecific.h>
#include <SystemConfiguration/SystemConfiguration.h>
#include <stdio.h>

int main() {
    UInt32 encoding = -1;
    char *ref = SCDynamicStoreCopyComputerName(NULL, &encoding);
    printf("SCDynamicStoreCopyComputerName encoding: %d\n", encoding);
    encoding = CFStringGetSystemEncoding();
    printf("CFStringGetSystemEncoding encoding: %d\n", encoding);
    int len = CFStringGetLength(ref);
    len = CFStringGetMaximumSizeForEncoding(len, kCFStringEncodingUTF8) + 1;
    char *bytes = malloc(len);
    bool result = CFStringGetCString(
        ref,
        bytes,
        len,
        kCFStringEncodingUTF8
    );
    if (result) {
        printf("cfstring conversion success\n");
        int index = 0;
        while(index != 100) {
            printf("%c", bytes[index]);
            index ++;
        }
    } else {
        printf("cfstring conversion failed\n");
    }
    return 0;
}
