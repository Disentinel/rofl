@interface Shape : NSObject
- (void)draw;
@end
@implementation Shape
+ (instancetype)shape { return [[self alloc] init]; }
- (void)draw { }
- (void)draw:(int)times { }
- (void)moveTo:(int)x y:(int)y { }
- (void)moveTo:(int)x { [self moveTo:x y:0]; }
@end
@interface Circle : Shape
@property (nonatomic, strong) Shape *inner;
@end
@implementation Circle
- (instancetype)init { self = [super init]; return self; }
- (void)draw { [super draw]; [self.inner draw:2]; [[Circle shape] draw]; [[[Shape alloc] init] moveTo:1]; }
@end
@implementation NSString (Shapes)
- (void)drawAsShape { }
@end
void use(NSString *s) { [s drawAsShape]; [s length]; }
