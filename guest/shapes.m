// Ordinary Objective-C, to be built by a real Apple-compatible compiler (clang).
// The few system classes are declared here so that no Apple SDK is needed.
typedef unsigned long NSUInteger;
@class NSString;
__attribute__((objc_root_class))
@interface NSObject { Class isa; } // the field matters: it sets where our own fields start
+ (instancetype)alloc;
- (instancetype)init;
- (Class)class;
@end
@interface NSString : NSObject
+ (instancetype)stringWithUTF8String:(const char *)s;
- (const char *)UTF8String;
- (NSUInteger)length;
@end
int printf(const char *, ...);

@protocol Drawable
- (void)draw;
@end

typedef struct { double x, y, w, h; } Box;

@interface Shape : NSObject <Drawable>
@property (nonatomic, strong) NSString *name;
@property (nonatomic) double scale;
+ (int)count;
- (double)area;
@end

static int made;
@implementation Shape
+ (void)load { printf("+load\n"); }
+ (int)count { return made; }
- (instancetype)init {
    if ((self = [super init])) { _name = @"shape"; _scale = 1; made++; }
    return self;
}
- (double)area { return 0; }
- (void)draw { printf("%s: area %.2f\n", self.name.UTF8String, self.area); }
@end

@interface Rectangle : Shape
- (instancetype)initWithBox:(Box)box;
@end
@implementation Rectangle { Box _box; }
- (instancetype)initWithBox:(Box)box {
    if ((self = [super init])) { _box = box; self.name = @"rectangle"; }
    return self;
}
- (double)area { return _box.w * _box.h * self.scale; }
- (void)draw { [super draw]; printf("  at %.1f, %.1f\n", _box.x, _box.y); }
@end

@interface Shape (Resizing)
- (void)growBy:(double)n;
@end
@implementation Shape (Resizing)
- (void)growBy:(double)n { self.scale *= n; }
@end

int main(void) {
    @autoreleasepool {
        Shape *plain = [[Shape alloc] init];
        Rectangle *r = [[Rectangle alloc] initWithBox:(Box){1, 2, 3, 4}];
        id<Drawable> items[] = { plain, r };
        for (int i = 0; i < 2; i++) [items[i] draw];
        [r growBy:2.5];
        r.name = [NSString stringWithUTF8String:"big rectangle"];
        [r draw];
        printf("made %d, name length %lu, right class %d\n", [Shape count], r.name.length, [r class] == [Rectangle class]);
    }
    return 0;
}
