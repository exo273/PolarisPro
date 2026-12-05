// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
#import "PolarisFake.h"
#import <objc/runtime.h>

NSErrorDomain const PolarisFakeErrorDomain = @"PolarisFakeMTL4";

void PolarisFakeLog(NSString *format, ...) {
    va_list args;
    va_start(args, format);
    NSString *text = [[NSString alloc] initWithFormat:format arguments:args];
    va_end(args);
    fprintf(stderr, "PolarisMTL4: %s\n", text.UTF8String);
}

static NSMutableArray<NSString *> *gMissing;

// Busca la firma de `sel` en los protocolos (y sus protocolos padre) de la clase.
static const char *ProtocolTypes(Protocol *proto, SEL sel) {
    for (int required = 1; required >= 0; required--) {
        struct objc_method_description d = protocol_getMethodDescription(proto, sel, required, YES);
        if (d.types) return d.types;
    }
    unsigned count = 0;
    Protocol *__unsafe_unretained *parents = protocol_copyProtocolList(proto, &count);
    const char *found = NULL;
    for (unsigned i = 0; i < count && !found; i++) found = ProtocolTypes(parents[i], sel);
    free(parents);
    return found;
}

@implementation PolarisFakeObject

- (instancetype)initWithDevice:(id<MTLDevice>)device {
    if ((self = [super init])) _device = device;
    return self;
}

+ (NSArray<NSString *> *)missingCalls {
    @synchronized(self) {
        return gMissing ? [gMissing copy] : @[];
    }
}

- (NSMethodSignature *)methodSignatureForSelector:(SEL)sel {
    NSMethodSignature *sig = [super methodSignatureForSelector:sel];
    if (sig) return sig;
    for (Class c = [self class]; c; c = class_getSuperclass(c)) {
        unsigned count = 0;
        Protocol *__unsafe_unretained *protos = class_copyProtocolList(c, &count);
        const char *types = NULL;
        for (unsigned i = 0; i < count && !types; i++) types = ProtocolTypes(protos[i], sel);
        free(protos);
        if (types) return [NSMethodSignature signatureWithObjCTypes:types];
    }
    return nil;
}

- (void)forwardInvocation:(NSInvocation *)invocation {
    NSString *name = [NSString stringWithFormat:@"-[%s %s]", class_getName([self class]),
                                                sel_getName(invocation.selector)];
    @synchronized([PolarisFakeObject class]) {
        if (!gMissing) gMissing = [NSMutableArray array];
        if (![gMissing containsObject:name]) {
            [gMissing addObject:name];
            PolarisFakeLog(@"no implementado: %@ (devuelve cero)", name);
        }
    }
    NSUInteger len = invocation.methodSignature.methodReturnLength;
    if (len > 0) {
        void *zero = calloc(1, len);
        [invocation setReturnValue:zero];
        free(zero);
    }
}

- (NSString *)description {
    return [NSString stringWithFormat:@"<%s %p label=%@>", class_getName([self class]),
                                      (void *)self, self.label];
}

@end
