#import "ViewController.h"
#import <math.h>
#import <pthread.h>
#import <setjmp.h>

// Struct returns (CGRect, CGSize) go through objc_msgSend_stret on armv7.
static CGRect Inset(UIView *view) {
  return CGRectInset(view.bounds, 8, 8);
}

@implementation ViewController {
  NSArray<NSString *> *_items;
  pthread_mutex_t _lock;
}

- (instancetype)init {
  if ((self = [super initWithStyle:UITableViewStylePlain])) {
    pthread_mutex_init(&_lock, NULL);
    NSMutableArray *items = [NSMutableArray array];
    for (NSInteger i = 0; i < 20; i++) {
      [items addObject:[NSString stringWithFormat:@"Row %ld", (long)i]];
    }
    _items = items;
  }
  return self;
}

- (void)viewDidLoad {
  [super viewDidLoad];
  self.title = @"armv7";
  [self.tableView registerClass:[UITableViewCell class] forCellReuseIdentifier:@"cell"];
  UILabel *label = [[UILabel alloc] initWithFrame:Inset(self.view)];
  label.text = [NSString stringWithFormat:@"%.1f x %.1f", (double)label.frame.size.width,
                                          (double)label.frame.size.height];
  label.textAlignment = NSTextAlignmentCenter;
  self.tableView.tableHeaderView = label;
  CGSize size = [label sizeThatFits:CGSizeMake(320, CGFLOAT_MAX)];
  CGFloat radius = sqrt(size.width * size.width + size.height * size.height);
  NSLog(@"header %@ radius %.2f", NSStringFromCGSize(size), (double)radius);

  dispatch_async(dispatch_get_global_queue(QOS_CLASS_UTILITY, 0), ^{
    long long total = 0;
    for (long long i = 1; i < 1000; i++) total += 1000000007LL / i % 97;  // 64-bit division
    unsigned divisor = (unsigned)self->_items.count;
    unsigned quotient = 1000u / (divisor ? divisor : 1);  // 32-bit division
    dispatch_async(dispatch_get_main_queue(), ^{
      NSLog(@"total %lld quotient %u", total, quotient);
    });
  });

  @try {
    [NSException raise:NSInternalInconsistencyException format:@"expected"];
  } @catch (NSException *e) {
    NSLog(@"caught %@", e.reason);
  }

  [[NSUserDefaults standardUserDefaults] setBool:YES forKey:@"launched"];
  NSURLSessionDataTask *task = [[NSURLSession sharedSession]
        dataTaskWithURL:[NSURL URLWithString:@"https://example.com"]
      completionHandler:^(NSData *data, NSURLResponse *response, NSError *error) {
        NSLog(@"%lu bytes", (unsigned long)data.length);
      }];
  [task resume];
}

- (NSInteger)tableView:(UITableView *)tableView numberOfRowsInSection:(NSInteger)section {
  return (NSInteger)_items.count;
}

- (UITableViewCell *)tableView:(UITableView *)tableView cellForRowAtIndexPath:(NSIndexPath *)indexPath {
  UITableViewCell *cell = [tableView dequeueReusableCellWithIdentifier:@"cell" forIndexPath:indexPath];
  cell.textLabel.text = _items[(NSUInteger)indexPath.row];
  return cell;
}

- (void)tableView:(UITableView *)tableView didSelectRowAtIndexPath:(NSIndexPath *)indexPath {
  [tableView deselectRowAtIndexPath:indexPath animated:YES];
  UIAlertController *alert = [UIAlertController alertControllerWithTitle:_items[(NSUInteger)indexPath.row]
                                                                  message:nil
                                                           preferredStyle:UIAlertControllerStyleAlert];
  [alert addAction:[UIAlertAction actionWithTitle:@"OK" style:UIAlertActionStyleDefault handler:nil]];
  [self presentViewController:alert animated:YES completion:nil];
}
@end
