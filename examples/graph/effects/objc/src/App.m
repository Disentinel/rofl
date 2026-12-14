#import <Foundation/Foundation.h>

@interface Api : NSObject
@property (nonatomic, strong) NSURLSession *session;
@property (nonatomic, strong) NSFileManager *files;
@end

@implementation Api
- (instancetype)init {
  self = [super init];
  self.session = [NSURLSession sharedSession];
  return self;
}
- (void)fetch:(NSURL *)url {
  NSURLSessionDataTask *task = [[NSURLSession sharedSession] dataTaskWithURL:url];
  [task resume];
}
- (void)upload:(NSURLRequest *)r data:(NSData *)d { [[self.session uploadTaskWithRequest:r fromData:d] resume]; }
- (BOOL)exists:(NSString *)p { return [self.files fileExistsAtPath:p]; }
- (void)retry:(NSURL *)u { [self fetch:u]; [NSThread sleepForTimeInterval:1]; }
@end

BOOL readConfig(NSString *path) { return [[NSFileManager defaultManager] fileExistsAtPath:path isDirectory:NULL]; }
NSArray *listDir(NSString *p) { NSFileManager *fm = [NSFileManager defaultManager]; return [fm contentsOfDirectoryAtPath:p error:nil]; }
void removeFile(NSURL *u) { [[NSFileManager defaultManager] removeItemAtURL:u error:nil]; }
void saveData(NSData *d, NSString *p) { [d writeToFile:p atomically:YES]; }
NSData *load(NSString *p) { return [[NSData alloc] initWithContentsOfFile:p]; }
NSString *home(void) { return [[[NSProcessInfo processInfo] environment] objectForKey:@"HOME"]; }
NSDate *stamp(void) { return [NSDate date]; }
NSString *newId(void) { return [[NSUUID UUID] UUIDString]; }
void say(NSString *s) { NSLog(@"%@", s); }
void quit(void) { exit(1); }
void run(void) { NSTask *t = [[NSTask alloc] init]; [t launch]; }
void remember(NSString *v) { [[NSUserDefaults standardUserDefaults] setObject:v forKey:@"k"]; }
int pure(int a) { return a + 1; }
BOOL ownCalls(void) { return readConfig(@"x"); }
