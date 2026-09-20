; ModuleID = 'list/test.c'
source_filename = "list/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.list_element = type { ptr, ptr }
%struct.list = type { ptr, ptr, i64 }
%struct.list_int_element = type { %struct.list_element, i32 }

@.str = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@.str.1 = private unnamed_addr constant [3 x i8] c"-h\00", align 1
@.str.2 = private unnamed_addr constant [7 x i8] c"--help\00", align 1
@.str.3 = private unnamed_addr constant [19 x i8] c"Usage %s: %s ARGS\0A\00", align 1
@.str.14 = private unnamed_addr constant [6 x i8] c"empty\00", align 1
@.str.15 = private unnamed_addr constant [10 x i8] c"non-empty\00", align 1
@.str.16 = private unnamed_addr constant [5 x i8] c"%lu\0A\00", align 1
@.str.17 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1
@str = private unnamed_addr constant [11 x i8] c"Arguments:\00", align 1
@str.18 = private unnamed_addr constant [29 x i8] c"  e: Return if list is empty\00", align 1
@str.19 = private unnamed_addr constant [22 x i8] c"  s: Return list size\00", align 1
@str.20 = private unnamed_addr constant [32 x i8] c"  p<NUM>: Prepend <NUM> to list\00", align 1
@str.21 = private unnamed_addr constant [31 x i8] c"  a<NUM>: Append <NUM> to list\00", align 1
@str.22 = private unnamed_addr constant [33 x i8] c"  f: Show front of list (if any)\00", align 1
@str.23 = private unnamed_addr constant [32 x i8] c"  b: Show back of list (if any)\00", align 1
@str.24 = private unnamed_addr constant [15 x i8] c"  l: Show list\00", align 1
@str.25 = private unnamed_addr constant [47 x i8] c"  g<NUM>: Get value at position <NUM> (if any)\00", align 1
@str.26 = private unnamed_addr constant [52 x i8] c"  r<NUM>: Remove element at position <NUM> (if any)\00", align 1

; Function Attrs: noinline nounwind uwtable
define dso_local void @__list_callback(ptr nocapture noundef readonly %0, ptr nocapture noundef readonly %1) local_unnamed_addr #0 {
  %3 = load ptr, ptr %0, align 8, !tbaa !5
  %4 = icmp eq ptr %3, null
  br i1 %4, label %5, label %6

5:                                                ; preds = %6, %2
  ret void

6:                                                ; preds = %2, %6
  %7 = phi ptr [ %9, %6 ], [ %3, %2 ]
  tail call void %1(ptr noundef nonnull %7) #15
  %8 = getelementptr inbounds %struct.list_element, ptr %7, i64 0, i32 1
  %9 = load ptr, ptr %8, align 8, !tbaa !5
  %10 = icmp eq ptr %9, null
  br i1 %10, label %5, label %6, !llvm.loop !9
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: write) uwtable
define dso_local void @list_init(ptr nocapture noundef writeonly %0) local_unnamed_addr #2 {
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(24) %0, i8 0, i64 24, i1 false)
  ret void
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define dso_local zeroext i1 @list_empty(ptr nocapture noundef readonly %0) local_unnamed_addr #3 {
  %2 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 2
  %3 = load i64, ptr %2, align 8, !tbaa !11
  %4 = icmp eq i64 %3, 0
  ret i1 %4
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define dso_local i64 @list_size(ptr nocapture noundef readonly %0) local_unnamed_addr #3 {
  %2 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 2
  %3 = load i64, ptr %2, align 8, !tbaa !11
  ret i64 %3
}

; Function Attrs: nofree noinline norecurse nosync nounwind memory(readwrite, inaccessiblemem: none) uwtable
define dso_local void @list_clear(ptr nocapture noundef %0) local_unnamed_addr #4 {
  %2 = tail call i64 @list_size(ptr noundef %0)
  %3 = icmp eq i64 %2, 0
  br i1 %3, label %4, label %5

4:                                                ; preds = %5, %1
  ret void

5:                                                ; preds = %1, %5
  %6 = phi i64 [ %9, %5 ], [ 0, %1 ]
  %7 = tail call fastcc ptr @__list_front(ptr noundef %0)
  %8 = tail call fastcc ptr @__list_remove(ptr noundef %0, ptr noundef %7)
  %9 = add nuw i64 %6, 1
  %10 = icmp eq i64 %9, %2
  br i1 %10, label %4, label %5, !llvm.loop !14
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, argmem: readwrite, inaccessiblemem: none) uwtable
define internal fastcc noundef ptr @__list_remove(ptr nocapture noundef %0, ptr noundef returned %1) unnamed_addr #5 {
  %3 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 2
  %4 = load i64, ptr %3, align 8, !tbaa !11
  %5 = add i64 %4, -1
  store i64 %5, ptr %3, align 8, !tbaa !11
  %6 = load ptr, ptr %1, align 8, !tbaa !15
  %7 = getelementptr inbounds %struct.list_element, ptr %1, i64 0, i32 1
  %8 = load ptr, ptr %7, align 8, !tbaa !17
  %9 = icmp eq ptr %8, null
  %10 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 1
  %11 = select i1 %9, ptr %10, ptr %8
  store ptr %6, ptr %11, align 8, !tbaa !5
  %12 = icmp eq ptr %6, null
  %13 = getelementptr inbounds %struct.list_element, ptr %6, i64 0, i32 1
  %14 = select i1 %12, ptr %0, ptr %13
  store ptr %8, ptr %14, align 8, !tbaa !5
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(16) %1, i8 0, i64 16, i1 false)
  ret ptr %1
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define internal fastcc ptr @__list_front(ptr nocapture noundef readonly %0) unnamed_addr #3 {
  %2 = load ptr, ptr %0, align 8, !tbaa !18
  ret ptr %2
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define dso_local ptr @list_int_front(ptr nocapture noundef readonly %0) local_unnamed_addr #3 {
  %2 = tail call fastcc ptr @__list_front(ptr noundef %0)
  %3 = icmp eq ptr %2, null
  %4 = getelementptr inbounds %struct.list_int_element, ptr %2, i64 0, i32 1
  %5 = select i1 %3, ptr null, ptr %4
  ret ptr %5
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define dso_local ptr @list_int_back(ptr nocapture noundef readonly %0) local_unnamed_addr #3 {
  %2 = tail call fastcc ptr @__list_back(ptr noundef %0)
  %3 = icmp eq ptr %2, null
  %4 = getelementptr inbounds %struct.list_int_element, ptr %2, i64 0, i32 1
  %5 = select i1 %3, ptr null, ptr %4
  ret ptr %5
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define internal fastcc ptr @__list_back(ptr nocapture noundef readonly %0) unnamed_addr #3 {
  %2 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 1
  %3 = load ptr, ptr %2, align 8, !tbaa !19
  ret ptr %3
}

; Function Attrs: mustprogress nofree noinline nounwind willreturn uwtable
define dso_local noundef i32 @list_int_push_front(ptr nocapture noundef %0, i32 noundef %1) local_unnamed_addr #6 {
  %3 = tail call noalias dereferenceable_or_null(24) ptr @malloc(i64 noundef 24) #16
  %4 = icmp eq ptr %3, null
  br i1 %4, label %7, label %5

5:                                                ; preds = %2
  %6 = getelementptr inbounds %struct.list_int_element, ptr %3, i64 0, i32 1
  store i32 %1, ptr %6, align 8, !tbaa !20
  tail call fastcc void @__list_push_front(ptr noundef %0, ptr noundef nonnull %3)
  br label %7

7:                                                ; preds = %2, %5
  %8 = phi i32 [ 0, %5 ], [ -1, %2 ]
  ret i32 %8
}

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #7

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, argmem: readwrite, inaccessiblemem: none) uwtable
define internal fastcc void @__list_push_front(ptr nocapture noundef %0, ptr noundef %1) unnamed_addr #5 {
  %3 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 2
  %4 = load i64, ptr %3, align 8, !tbaa !11
  %5 = add i64 %4, 1
  store i64 %5, ptr %3, align 8, !tbaa !11
  store ptr null, ptr %1, align 8, !tbaa !15
  %6 = load ptr, ptr %0, align 8, !tbaa !18
  %7 = getelementptr inbounds %struct.list_element, ptr %1, i64 0, i32 1
  store ptr %6, ptr %7, align 8, !tbaa !17
  %8 = icmp eq ptr %6, null
  %9 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 1
  %10 = select i1 %8, ptr %9, ptr %6
  store ptr %1, ptr %10, align 8, !tbaa !5
  store ptr %1, ptr %0, align 8, !tbaa !18
  ret void
}

; Function Attrs: mustprogress nofree noinline nounwind willreturn uwtable
define dso_local noundef i32 @list_int_push_back(ptr nocapture noundef %0, i32 noundef %1) local_unnamed_addr #6 {
  %3 = tail call noalias dereferenceable_or_null(24) ptr @malloc(i64 noundef 24) #16
  %4 = icmp eq ptr %3, null
  br i1 %4, label %7, label %5

5:                                                ; preds = %2
  %6 = getelementptr inbounds %struct.list_int_element, ptr %3, i64 0, i32 1
  store i32 %1, ptr %6, align 8, !tbaa !20
  tail call fastcc void @__list_push_back(ptr noundef %0, ptr noundef nonnull %3)
  br label %7

7:                                                ; preds = %2, %5
  %8 = phi i32 [ 0, %5 ], [ -1, %2 ]
  ret i32 %8
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, argmem: readwrite, inaccessiblemem: none) uwtable
define internal fastcc void @__list_push_back(ptr nocapture noundef %0, ptr noundef %1) unnamed_addr #5 {
  %3 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 2
  %4 = load i64, ptr %3, align 8, !tbaa !11
  %5 = add i64 %4, 1
  store i64 %5, ptr %3, align 8, !tbaa !11
  %6 = getelementptr inbounds %struct.list_element, ptr %1, i64 0, i32 1
  store ptr null, ptr %6, align 8, !tbaa !17
  %7 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 1
  %8 = load ptr, ptr %7, align 8, !tbaa !19
  store ptr %8, ptr %1, align 8, !tbaa !15
  %9 = icmp eq ptr %8, null
  %10 = getelementptr inbounds %struct.list_element, ptr %8, i64 0, i32 1
  %11 = select i1 %9, ptr %0, ptr %10
  store ptr %1, ptr %11, align 8, !tbaa !5
  store ptr %1, ptr %7, align 8, !tbaa !19
  ret void
}

; Function Attrs: nofree noinline norecurse nosync nounwind memory(read, inaccessiblemem: none) uwtable
define dso_local ptr @list_int_get(ptr nocapture noundef readonly %0, i64 noundef %1) local_unnamed_addr #8 {
  %3 = tail call fastcc ptr @__list_get(ptr noundef %0, i64 noundef %1)
  %4 = icmp eq ptr %3, null
  %5 = getelementptr inbounds %struct.list_int_element, ptr %3, i64 0, i32 1
  %6 = select i1 %4, ptr null, ptr %5
  ret ptr %6
}

; Function Attrs: nofree noinline norecurse nosync nounwind memory(read, inaccessiblemem: none) uwtable
define internal fastcc ptr @__list_get(ptr nocapture noundef readonly %0, i64 noundef %1) unnamed_addr #8 {
  %3 = getelementptr inbounds %struct.list, ptr %0, i64 0, i32 2
  %4 = load i64, ptr %3, align 8, !tbaa !11
  %5 = icmp ugt i64 %4, %1
  br i1 %5, label %6, label %46

6:                                                ; preds = %2
  %7 = load ptr, ptr %0, align 8, !tbaa !5
  %8 = icmp eq i64 %1, 0
  br i1 %8, label %46, label %9

9:                                                ; preds = %6
  %10 = and i64 %1, 7
  %11 = icmp ult i64 %1, 8
  br i1 %11, label %35, label %12

12:                                               ; preds = %9
  %13 = and i64 %1, -8
  br label %14

14:                                               ; preds = %14, %12
  %15 = phi ptr [ %7, %12 ], [ %32, %14 ]
  %16 = phi i64 [ 0, %12 ], [ %33, %14 ]
  %17 = getelementptr inbounds %struct.list_element, ptr %15, i64 0, i32 1
  %18 = load ptr, ptr %17, align 8, !tbaa !5
  %19 = getelementptr inbounds %struct.list_element, ptr %18, i64 0, i32 1
  %20 = load ptr, ptr %19, align 8, !tbaa !5
  %21 = getelementptr inbounds %struct.list_element, ptr %20, i64 0, i32 1
  %22 = load ptr, ptr %21, align 8, !tbaa !5
  %23 = getelementptr inbounds %struct.list_element, ptr %22, i64 0, i32 1
  %24 = load ptr, ptr %23, align 8, !tbaa !5
  %25 = getelementptr inbounds %struct.list_element, ptr %24, i64 0, i32 1
  %26 = load ptr, ptr %25, align 8, !tbaa !5
  %27 = getelementptr inbounds %struct.list_element, ptr %26, i64 0, i32 1
  %28 = load ptr, ptr %27, align 8, !tbaa !5
  %29 = getelementptr inbounds %struct.list_element, ptr %28, i64 0, i32 1
  %30 = load ptr, ptr %29, align 8, !tbaa !5
  %31 = getelementptr inbounds %struct.list_element, ptr %30, i64 0, i32 1
  %32 = load ptr, ptr %31, align 8, !tbaa !5
  %33 = add i64 %16, 8
  %34 = icmp eq i64 %33, %13
  br i1 %34, label %35, label %14, !llvm.loop !23

35:                                               ; preds = %14, %9
  %36 = phi ptr [ undef, %9 ], [ %32, %14 ]
  %37 = phi ptr [ %7, %9 ], [ %32, %14 ]
  %38 = icmp eq i64 %10, 0
  br i1 %38, label %46, label %39

39:                                               ; preds = %35, %39
  %40 = phi ptr [ %43, %39 ], [ %37, %35 ]
  %41 = phi i64 [ %44, %39 ], [ 0, %35 ]
  %42 = getelementptr inbounds %struct.list_element, ptr %40, i64 0, i32 1
  %43 = load ptr, ptr %42, align 8, !tbaa !5
  %44 = add i64 %41, 1
  %45 = icmp eq i64 %44, %10
  br i1 %45, label %46, label %39, !llvm.loop !24

46:                                               ; preds = %35, %39, %6, %2
  %47 = phi ptr [ null, %2 ], [ %7, %6 ], [ %36, %35 ], [ %43, %39 ]
  ret ptr %47
}

; Function Attrs: noinline nounwind uwtable
define dso_local noundef i32 @list_int_remove(ptr nocapture noundef %0, i64 noundef %1) local_unnamed_addr #0 {
  %3 = tail call fastcc ptr @__list_get(ptr noundef %0, i64 noundef %1)
  %4 = icmp eq ptr %3, null
  br i1 %4, label %7, label %5

5:                                                ; preds = %2
  %6 = tail call fastcc ptr @__list_remove(ptr noundef %0, ptr noundef nonnull %3)
  tail call void @free(ptr noundef nonnull %3) #15
  br label %7

7:                                                ; preds = %2, %5
  %8 = phi i32 [ 0, %5 ], [ -1, %2 ]
  ret i32 %8
}

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #9

; Function Attrs: nofree noinline nounwind uwtable
define dso_local void @__list_int_print_helper(ptr nocapture noundef readonly %0) #10 {
  %2 = getelementptr inbounds %struct.list_int_element, ptr %0, i64 0, i32 1
  %3 = load i32, ptr %2, align 8, !tbaa !20
  %4 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %3)
  %5 = getelementptr inbounds %struct.list_element, ptr %0, i64 0, i32 1
  %6 = load ptr, ptr %5, align 8, !tbaa !26
  %7 = icmp eq ptr %6, null
  %8 = select i1 %7, i32 10, i32 32
  %9 = tail call i32 @putchar(i32 noundef %8)
  ret void
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #11

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #11

; Function Attrs: noinline nounwind uwtable
define dso_local void @list_int_print(ptr nocapture noundef readonly %0) local_unnamed_addr #0 {
  tail call void @__list_callback(ptr noundef %0, ptr noundef nonnull @__list_int_print_helper)
  ret void
}

; Function Attrs: noinline nounwind uwtable
define dso_local noundef i32 @main(i32 noundef %0, ptr nocapture noundef readonly %1) local_unnamed_addr #0 {
  %3 = alloca %struct.list, align 8
  %4 = icmp eq i32 %0, 1
  br i1 %4, label %13, label %5

5:                                                ; preds = %2
  %6 = getelementptr inbounds ptr, ptr %1, i64 1
  %7 = load ptr, ptr %6, align 8, !tbaa !5
  %8 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %7, ptr noundef nonnull dereferenceable(3) @.str.1) #17
  %9 = icmp eq i32 %8, 0
  br i1 %9, label %13, label %10

10:                                               ; preds = %5
  %11 = tail call i32 @strcmp(ptr noundef nonnull dereferenceable(1) %7, ptr noundef nonnull dereferenceable(7) @.str.2) #17
  %12 = icmp eq i32 %11, 0
  br i1 %12, label %13, label %26

13:                                               ; preds = %10, %5, %2
  %14 = load ptr, ptr %1, align 8, !tbaa !5
  %15 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.3, ptr noundef %14, ptr noundef %14)
  %16 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str)
  %17 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.18)
  %18 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.19)
  %19 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.20)
  %20 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.21)
  %21 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.22)
  %22 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.23)
  %23 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.24)
  %24 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.25)
  %25 = tail call i32 @puts(ptr nonnull dereferenceable(1) @str.26)
  br label %78

26:                                               ; preds = %10
  call void @llvm.lifetime.start.p0(i64 24, ptr nonnull %3) #15
  call void @list_init(ptr noundef nonnull %3)
  %27 = icmp sgt i32 %0, 1
  br i1 %27, label %28, label %76

28:                                               ; preds = %26
  %29 = zext nneg i32 %0 to i64
  br label %30

30:                                               ; preds = %28, %73
  %31 = phi i64 [ 1, %28 ], [ %74, %73 ]
  %32 = getelementptr inbounds ptr, ptr %1, i64 %31
  %33 = load ptr, ptr %32, align 8, !tbaa !5
  %34 = load i8, ptr %33, align 1, !tbaa !27
  switch i8 %34, label %73 [
    i8 101, label %35
    i8 115, label %41
    i8 112, label %44
    i8 97, label %49
    i8 102, label %54
    i8 98, label %60
    i8 108, label %66
    i8 114, label %67
    i8 99, label %72
  ]

35:                                               ; preds = %30
  %36 = call zeroext i1 @list_empty(ptr noundef nonnull %3)
  br i1 %36, label %37, label %39

37:                                               ; preds = %35
  %38 = tail call i32 @puts(ptr noundef nonnull dereferenceable(1) @.str.14)
  br label %73

39:                                               ; preds = %35
  %40 = tail call i32 @puts(ptr noundef nonnull dereferenceable(1) @.str.15)
  br label %73

41:                                               ; preds = %30
  %42 = call i64 @list_size(ptr noundef nonnull %3)
  %43 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.16, i64 noundef %42)
  br label %73

44:                                               ; preds = %30
  %45 = getelementptr inbounds i8, ptr %33, i64 1
  %46 = tail call i32 @atoi(ptr nocapture noundef nonnull %45) #17
  %47 = call i32 @list_int_push_front(ptr noundef nonnull %3, i32 noundef %46), !range !28
  %48 = icmp eq i32 %47, 0
  br i1 %48, label %73, label %76

49:                                               ; preds = %30
  %50 = getelementptr inbounds i8, ptr %33, i64 1
  %51 = tail call i32 @atoi(ptr nocapture noundef nonnull %50) #17
  %52 = call i32 @list_int_push_back(ptr noundef nonnull %3, i32 noundef %51), !range !28
  %53 = icmp eq i32 %52, 0
  br i1 %53, label %73, label %76

54:                                               ; preds = %30
  %55 = call ptr @list_int_front(ptr noundef nonnull %3)
  %56 = icmp eq ptr %55, null
  br i1 %56, label %73, label %57

57:                                               ; preds = %54
  %58 = load i32, ptr %55, align 4, !tbaa !29
  %59 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.17, i32 noundef %58)
  br label %73

60:                                               ; preds = %30
  %61 = call ptr @list_int_back(ptr noundef nonnull %3)
  %62 = icmp eq ptr %61, null
  br i1 %62, label %73, label %63

63:                                               ; preds = %60
  %64 = load i32, ptr %61, align 4, !tbaa !29
  %65 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str.17, i32 noundef %64)
  br label %73

66:                                               ; preds = %30
  call void @list_int_print(ptr noundef nonnull %3)
  br label %73

67:                                               ; preds = %30
  %68 = getelementptr inbounds i8, ptr %33, i64 1
  %69 = tail call i32 @atoi(ptr nocapture noundef nonnull %68) #17
  %70 = sext i32 %69 to i64
  %71 = call i32 @list_int_remove(ptr noundef nonnull %3, i64 noundef %70), !range !28
  br label %73

72:                                               ; preds = %30
  call void @list_clear(ptr noundef nonnull %3)
  br label %73

73:                                               ; preds = %60, %63, %54, %57, %41, %66, %67, %72, %39, %37, %44, %49, %30
  %74 = add nuw nsw i64 %31, 1
  %75 = icmp eq i64 %74, %29
  br i1 %75, label %76, label %30, !llvm.loop !30

76:                                               ; preds = %73, %44, %49, %26
  %77 = phi i32 [ 0, %26 ], [ -1, %49 ], [ -1, %44 ], [ 0, %73 ]
  call void @llvm.lifetime.end.p0(i64 24, ptr nonnull %3) #15
  br label %78

78:                                               ; preds = %76, %13
  %79 = phi i32 [ -1, %13 ], [ %77, %76 ]
  ret i32 %79
}

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare i32 @strcmp(ptr nocapture noundef, ptr nocapture noundef) local_unnamed_addr #12

; Function Attrs: nofree nounwind
declare noundef i32 @puts(ptr nocapture noundef readonly) local_unnamed_addr #11

; Function Attrs: mustprogress nofree nounwind willreturn memory(read)
declare i32 @atoi(ptr nocapture noundef) local_unnamed_addr #13

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #14

attributes #0 = { noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: write) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nofree noinline norecurse nosync nounwind memory(readwrite, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(write, argmem: readwrite, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { mustprogress nofree noinline nounwind willreturn uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #7 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #8 = { nofree noinline norecurse nosync nounwind memory(read, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #9 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #10 = { nofree noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #11 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #12 = { mustprogress nofree nounwind willreturn memory(argmem: read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #13 = { mustprogress nofree nounwind willreturn memory(read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #14 = { nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #15 = { nounwind }
attributes #16 = { nounwind allocsize(0) }
attributes #17 = { nounwind willreturn memory(read) }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!5 = !{!6, !6, i64 0}
!6 = !{!"any pointer", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = distinct !{!9, !10}
!10 = !{!"llvm.loop.mustprogress"}
!11 = !{!12, !13, i64 16}
!12 = !{!"list", !6, i64 0, !6, i64 8, !13, i64 16}
!13 = !{!"long", !7, i64 0}
!14 = distinct !{!14, !10}
!15 = !{!16, !6, i64 0}
!16 = !{!"list_element", !6, i64 0, !6, i64 8}
!17 = !{!16, !6, i64 8}
!18 = !{!12, !6, i64 0}
!19 = !{!12, !6, i64 8}
!20 = !{!21, !22, i64 16}
!21 = !{!"list_int_element", !16, i64 0, !22, i64 16}
!22 = !{!"int", !7, i64 0}
!23 = distinct !{!23, !10}
!24 = distinct !{!24, !25}
!25 = !{!"llvm.loop.unroll.disable"}
!26 = !{!21, !6, i64 8}
!27 = !{!7, !7, i64 0}
!28 = !{i32 -1, i32 1}
!29 = !{!22, !22, i64 0}
!30 = distinct !{!30, !10}
