; ModuleID = 'main_return_42/test.c'
source_filename = "main_return_42/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

; Function Attrs: noinline nounwind optnone sspstrong uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  %17 = alloca i32, align 4
  %18 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 1, ptr %4, align 4
  store i32 2, ptr %5, align 4
  store i32 3, ptr %6, align 4
  store i32 4, ptr %7, align 4
  store i32 5, ptr %8, align 4
  store i32 6, ptr %9, align 4
  store i32 7, ptr %10, align 4
  store i32 8, ptr %11, align 4
  store i32 9, ptr %12, align 4
  store i32 10, ptr %13, align 4
  store i32 11, ptr %14, align 4
  store i32 12, ptr %15, align 4
  store i32 13, ptr %16, align 4
  store i32 14, ptr %17, align 4
  store i32 15, ptr %18, align 4
  %19 = load i32, ptr %3, align 4
  %20 = load i32, ptr %4, align 4
  %21 = load i32, ptr %5, align 4
  %22 = load i32, ptr %6, align 4
  %23 = load i32, ptr %7, align 4
  %24 = load i32, ptr %8, align 4
  %25 = load i32, ptr %9, align 4
  %26 = load i32, ptr %10, align 4
  %27 = load i32, ptr %11, align 4
  %28 = load i32, ptr %12, align 4
  %29 = load i32, ptr %13, align 4
  %30 = load i32, ptr %14, align 4
  %31 = load i32, ptr %15, align 4
  %32 = load i32, ptr %16, align 4
  %33 = load i32, ptr %17, align 4
  %34 = load i32, ptr %18, align 4
  %35 = add nsw i32 %19, %20
  %36 = add nsw i32 %35, %21
  %37 = add nsw i32 %36, %22
  %38 = add nsw i32 %37, %23
  %39 = add nsw i32 %38, %24
  %40 = add nsw i32 %39, %25
  %41 = add nsw i32 %40, %26
  %42 = add nsw i32 %41, %27
  %43 = add nsw i32 %42, %28
  %44 = add nsw i32 %43, %29
  %45 = add nsw i32 %44, %30
  %46 = add nsw i32 %45, %31
  %47 = add nsw i32 %46, %32
  %48 = add nsw i32 %47, %33
  %49 = add nsw i32 %48, %34
  ret i32 %49
}

attributes #0 = { noinline nounwind optnone sspstrong uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

!llvm.module.flags = !{!0, !1, !2, !3, !4}
!llvm.ident = !{!5}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{i32 7, !"frame-pointer", i32 2}
!5 = !{!"clang version 16.0.6"}
