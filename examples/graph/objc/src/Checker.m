@interface Checker : NSObject
- (BOOL)check:(NSString *)s;
+ (Checker *)make;
@end
@implementation Checker
- (BOOL)check:(NSString *)s { return YES; }
+ (Checker *)make { return [[Checker alloc] init]; }
@end
int helper(void) { return 1; }
