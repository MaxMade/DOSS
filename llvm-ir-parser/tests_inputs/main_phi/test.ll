source_filename = "test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

define dso_local i32 @main(i32 %0, i8** %1) {
  %3 = alloca i32, align 4 ; 
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store i32 %0, i32* %3, align 4
  store i32 0, i32* %4, align 4
  store i32 0, i32* %5, align 4
  store i32 0, i32* %6, align 4
  %7 = load i32, i32* %3, align 4
  %8 = icmp eq i32 %7, 1
  br i1 %8, label %9, label %11

9:
  store i32 1, i32* %4, align 4
  %10 = load i32, i32* %4, align 4
  br label %13

11:
  store i32 2, i32* %5, align 4
  %12 = load i32, i32* %5, align 4
  br label %13

13:
  %14 = phi i32 [%10, %9], [%12, %11]
  ret i32 %14
}
