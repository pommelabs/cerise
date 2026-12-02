// Uses the navigation, tab, sheet, search and transition APIs that
// react-native-screens, react-native-gesture-handler and Expo use, plus the
// keychain, NSPredicate and JavaScriptCore.
#import <UIKit/UIKit.h>
#import <Security/Security.h>
#import <JavaScriptCore/JavaScriptCore.h>

@interface HelloTransition : NSObject <UIViewControllerAnimatedTransitioning>
@end
@implementation HelloTransition
- (NSTimeInterval)transitionDuration:(id<UIViewControllerContextTransitioning>)ctx {
  return 0.3;
}
- (void)animateTransition:(id<UIViewControllerContextTransitioning>)ctx {
  UIView *to = [ctx viewForKey:UITransitionContextToViewKey];
  [ctx.containerView addSubview:to];
  UIViewPropertyAnimator *animator =
      [[UIViewPropertyAnimator alloc] initWithDuration:[self transitionDuration:ctx]
                                      timingParameters:[[UISpringTimingParameters alloc] initWithDampingRatio:0.8]];
  [animator addAnimations:^{ to.alpha = 1; }];
  [animator addCompletion:^(UIViewAnimatingPosition position) {
    [ctx completeTransition:!ctx.transitionWasCancelled];
  }];
  [animator startAnimation];
}
@end

@interface HelloRecognizer : UIGestureRecognizer
@end
@implementation HelloRecognizer
- (void)touchesEnded:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  self.state = UIGestureRecognizerStateEnded;
}
- (void)cancel {
  [self reset];
}
@end

UIViewController *HelloNavigation(void) {
  UIViewController *root = [UIViewController new];
  root.navigationItem.title = @"Hello";
  root.navigationItem.largeTitleDisplayMode = UINavigationItemLargeTitleDisplayModeAlways;
  root.navigationItem.backButtonDisplayMode = UINavigationItemBackButtonDisplayModeMinimal;
  UIBarButtonItem *item = [[UIBarButtonItem alloc] initWithTitle:@"Done"
                                                           style:UIBarButtonItemStylePlain
                                                          target:nil
                                                          action:NULL];
  root.navigationItem.rightBarButtonItems = @[ item ];
  UISearchController *search = [[UISearchController alloc] initWithSearchResultsController:nil];
  search.searchBar.placeholder = @"Search";
  root.navigationItem.searchController = search;

  UINavigationBarAppearance *appearance = [UINavigationBarAppearance new];
  [appearance configureWithOpaqueBackground];
  appearance.backgroundColor = UIColor.systemBackgroundColor;
  root.navigationItem.standardAppearance = appearance;

  UINavigationController *nav = [[UINavigationController alloc] initWithRootViewController:root];
  nav.navigationBar.prefersLargeTitles = YES;
  nav.interactivePopGestureRecognizer.enabled = YES;

  UITabBarController *tabs = [UITabBarController new];
  // @available needs compiler-rt, which this test doesn't link.
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wunguarded-availability-new"
  if ([tabs respondsToSelector:@selector(setTabs:)]) {
    UITab *tab = [[UITab alloc] initWithTitle:@"Home"
                                        image:nil
                                   identifier:@"home"
                       viewControllerProvider:^UIViewController *(UITab *t) { return nav; }];
    tab.badgeValue = @"1";
    tabs.tabs = @[ tab ];
    tabs.mode = UITabBarControllerModeTabBar;
  } else {
    tabs.viewControllers = @[ nav ];
  }
#pragma clang diagnostic pop
  UITabBarAppearance *tabAppearance = [UITabBarAppearance new];
  tabAppearance.stackedLayoutAppearance.selected.iconColor = UIColor.systemBlueColor;
  tabs.tabBar.standardAppearance = tabAppearance;

  UIViewController *sheet = [UIViewController new];
  UISheetPresentationController *sheetController = sheet.sheetPresentationController;
  sheetController.detents = @[ UISheetPresentationControllerDetent.mediumDetent ];
  sheetController.prefersGrabberVisible = YES;

  UISplitViewController *split =
      [[UISplitViewController alloc] initWithStyle:UISplitViewControllerStyleDoubleColumn];
  [split setViewController:tabs forColumn:UISplitViewControllerColumnPrimary];
  split.preferredDisplayMode = UISplitViewControllerDisplayModeOneBesideSecondary;
  return split;
}

BOOL HelloKeychain(NSString *value) {
  NSDictionary *query = @{
    (__bridge id)kSecClass : (__bridge id)kSecClassGenericPassword,
    (__bridge id)kSecAttrService : @"dev.pommelabs.hello",
    (__bridge id)kSecValueData : [value dataUsingEncoding:NSUTF8StringEncoding],
    (__bridge id)kSecAttrAccessible : (__bridge id)kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
  };
  SecItemDelete((__bridge CFDictionaryRef)query);
  return SecItemAdd((__bridge CFDictionaryRef)query, NULL) == errSecSuccess;
}

NSArray *HelloFilter(NSArray<UIGestureRecognizer *> *recognizers) {
  return [recognizers filteredArrayUsingPredicate:
                          [NSPredicate predicateWithBlock:^BOOL(id r, NSDictionary *bindings) {
                            return [r isKindOfClass:HelloRecognizer.class];
                          }]];
}

double HelloEvaluate(void) {
  JSGlobalContextRef ctx = JSGlobalContextCreate(NULL);
  JSStringRef script = JSStringCreateWithUTF8CString("1 + 1");
  JSValueRef result = JSEvaluateScript(ctx, script, NULL, NULL, 0, NULL);
  double value = JSValueToNumber(ctx, result, NULL);
  JSStringRelease(script);
  JSGlobalContextRelease(ctx);
  return TRUE ? value : 0;
}
