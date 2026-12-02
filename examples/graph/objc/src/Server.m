@interface Server : NSObject
@end
@implementation Server
- (void)run {
  [self start:1];
  Checker *c = [Checker make];
  [c check:@"x"];
  helper();
}
- (void)start:(int)n { }
@end
