; ModuleID = 'kv_store/test.c'
source_filename = "kv_store/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.kv_store_ops = type { ptr, ptr, ptr, ptr }
%struct.kv_store = type { [1021 x ptr], ptr }
%struct.kv_store_int_entry = type { i32, i32 }
%struct.kv_store_int_node = type { %struct.kv_store_node, i32, i32 }
%struct.kv_store_node = type { ptr }
%struct.kv_store_int = type { %struct.kv_store }

@KV_STORE_INT_OPS = internal constant %struct.kv_store_ops { ptr @kv_store_int_alloc, ptr @kv_store_int_hash, ptr @kv_store_int_eq, ptr @kv_store_int_free }, align 8
@.str = private unnamed_addr constant [20 x i8] c"Key: %d, Value: %d\0A\00", align 1

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: write) uwtable
define dso_local void @kv_store_init(ptr nocapture noundef writeonly %0, ptr noundef %1) local_unnamed_addr #0 {
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(8168) %0, i8 0, i64 8168, i1 false)
  %3 = getelementptr inbounds %struct.kv_store, ptr %0, i64 0, i32 1
  store ptr %1, ptr %3, align 8, !tbaa !5
  ret void
}

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #1

; Function Attrs: noinline nounwind uwtable
define dso_local void @kv_store_insert(ptr nocapture noundef %0, ptr noundef %1) local_unnamed_addr #2 {
  %3 = getelementptr inbounds %struct.kv_store, ptr %0, i64 0, i32 1
  %4 = load ptr, ptr %3, align 8, !tbaa !5
  %5 = load ptr, ptr %4, align 8, !tbaa !10
  %6 = tail call ptr %5(ptr noundef %1) #11
  %7 = load ptr, ptr %3, align 8, !tbaa !5
  %8 = getelementptr inbounds %struct.kv_store_ops, ptr %7, i64 0, i32 1
  %9 = load ptr, ptr %8, align 8, !tbaa !12
  %10 = tail call i64 %9(ptr noundef %6) #11
  %11 = urem i64 %10, 1021
  %12 = getelementptr inbounds [1021 x ptr], ptr %0, i64 0, i64 %11
  %13 = load ptr, ptr %12, align 8, !tbaa !13
  store ptr %13, ptr %6, align 8, !tbaa !14
  store ptr %6, ptr %12, align 8, !tbaa !13
  ret void
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #3

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #3

; Function Attrs: noinline nounwind uwtable
define dso_local ptr @kv_store_get(ptr nocapture noundef readonly %0, ptr noundef %1) local_unnamed_addr #2 {
  %3 = getelementptr inbounds %struct.kv_store, ptr %0, i64 0, i32 1
  %4 = load ptr, ptr %3, align 8, !tbaa !5
  %5 = load ptr, ptr %4, align 8, !tbaa !10
  %6 = tail call ptr %5(ptr noundef %1) #11
  %7 = load ptr, ptr %3, align 8, !tbaa !5
  %8 = getelementptr inbounds %struct.kv_store_ops, ptr %7, i64 0, i32 1
  %9 = load ptr, ptr %8, align 8, !tbaa !12
  %10 = tail call i64 %9(ptr noundef %6) #11
  %11 = urem i64 %10, 1021
  %12 = getelementptr inbounds [1021 x ptr], ptr %0, i64 0, i64 %11
  br label %13

13:                                               ; preds = %17, %2
  %14 = phi ptr [ %12, %2 ], [ %15, %17 ]
  %15 = load ptr, ptr %14, align 8, !tbaa !13
  %16 = icmp eq ptr %15, null
  br i1 %16, label %22, label %17

17:                                               ; preds = %13
  %18 = load ptr, ptr %3, align 8, !tbaa !5
  %19 = getelementptr inbounds %struct.kv_store_ops, ptr %18, i64 0, i32 2
  %20 = load ptr, ptr %19, align 8, !tbaa !16
  %21 = tail call zeroext i1 %20(ptr noundef nonnull %15, ptr noundef %1) #11
  br i1 %21, label %22, label %13, !llvm.loop !17

22:                                               ; preds = %17, %13
  ret ptr %15
}

; Function Attrs: noinline nounwind uwtable
define dso_local void @kv_store_iter(ptr noundef %0, ptr nocapture noundef readonly %1, ptr noundef %2) local_unnamed_addr #2 {
  br label %5

4:                                                ; preds = %14
  ret void

5:                                                ; preds = %3, %14
  %6 = phi i64 [ 0, %3 ], [ %15, %14 ]
  %7 = getelementptr inbounds [1021 x ptr], ptr %0, i64 0, i64 %6
  %8 = load ptr, ptr %7, align 8, !tbaa !13
  %9 = icmp eq ptr %8, null
  br i1 %9, label %14, label %10

10:                                               ; preds = %5, %10
  %11 = phi ptr [ %12, %10 ], [ %8, %5 ]
  %12 = load ptr, ptr %11, align 8, !tbaa !14
  tail call void %1(ptr noundef %0, ptr noundef nonnull %11, ptr noundef %2) #11
  %13 = icmp eq ptr %12, null
  br i1 %13, label %14, label %10, !llvm.loop !19

14:                                               ; preds = %10, %5
  %15 = add nuw nsw i64 %6, 1
  %16 = icmp eq i64 %15, 1021
  br i1 %16, label %4, label %5, !llvm.loop !20
}

; Function Attrs: noinline nounwind uwtable
define dso_local void @kv_store_destroy(ptr noundef %0) local_unnamed_addr #2 {
  tail call void @kv_store_iter(ptr noundef %0, ptr noundef nonnull @kv_store_destroy_helper, ptr noundef null)
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(8168) %0, i8 0, i64 8168, i1 false)
  ret void
}

; Function Attrs: noinline nounwind uwtable
define internal void @kv_store_destroy_helper(ptr nocapture noundef readonly %0, ptr noundef %1, ptr nocapture readnone %2) #2 {
  %4 = getelementptr inbounds %struct.kv_store, ptr %0, i64 0, i32 1
  %5 = load ptr, ptr %4, align 8, !tbaa !5
  %6 = getelementptr inbounds %struct.kv_store_ops, ptr %5, i64 0, i32 3
  %7 = load ptr, ptr %6, align 8, !tbaa !21
  tail call void %7(ptr noundef %1) #11
  ret void
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: write) uwtable
define dso_local void @kv_store_int_init(ptr nocapture noundef writeonly %0) local_unnamed_addr #0 {
  tail call void @kv_store_init(ptr noundef %0, ptr noundef nonnull @KV_STORE_INT_OPS)
  ret void
}

; Function Attrs: noinline nounwind uwtable
define dso_local void @kv_store_int_insert(ptr nocapture noundef %0, i32 noundef %1, i32 noundef %2) local_unnamed_addr #2 {
  %4 = alloca %struct.kv_store_int_entry, align 4
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4) #11
  store i32 %1, ptr %4, align 4, !tbaa !22
  %5 = getelementptr inbounds %struct.kv_store_int_entry, ptr %4, i64 0, i32 1
  store i32 %2, ptr %5, align 4, !tbaa !25
  call void @kv_store_insert(ptr noundef %0, ptr noundef nonnull %4)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4) #11
  ret void
}

; Function Attrs: noinline nounwind uwtable
define dso_local void @kv_store_int_dump(ptr noundef %0) local_unnamed_addr #2 {
  tail call void @kv_store_iter(ptr noundef %0, ptr noundef nonnull @kv_store_int_iter_print, ptr noundef null)
  ret void
}

; Function Attrs: nofree noinline nounwind uwtable
define internal void @kv_store_int_iter_print(ptr nocapture readnone %0, ptr nocapture noundef readonly %1, ptr nocapture readnone %2) #4 {
  %4 = getelementptr inbounds %struct.kv_store_int_node, ptr %1, i64 0, i32 1
  %5 = load i32, ptr %4, align 8, !tbaa !26
  %6 = getelementptr inbounds %struct.kv_store_int_node, ptr %1, i64 0, i32 2
  %7 = load i32, ptr %6, align 4, !tbaa !28
  %8 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %5, i32 noundef %7)
  ret void
}

; Function Attrs: noinline nounwind uwtable
define dso_local noundef zeroext i1 @kv_store_int_get(ptr nocapture noundef readonly %0, i32 noundef %1, ptr nocapture noundef writeonly %2) local_unnamed_addr #2 {
  %4 = alloca %struct.kv_store_int_entry, align 4
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4) #11
  store i32 %1, ptr %4, align 4, !tbaa !22
  %5 = getelementptr inbounds %struct.kv_store_int_entry, ptr %4, i64 0, i32 1
  store i32 0, ptr %5, align 4, !tbaa !25
  %6 = call ptr @kv_store_get(ptr noundef %0, ptr noundef nonnull %4)
  %7 = icmp ne ptr %6, null
  br i1 %7, label %8, label %11

8:                                                ; preds = %3
  %9 = getelementptr inbounds %struct.kv_store_int_node, ptr %6, i64 0, i32 2
  %10 = load i32, ptr %9, align 4, !tbaa !28
  store i32 %10, ptr %2, align 4, !tbaa !29
  br label %11

11:                                               ; preds = %3, %8
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4) #11
  ret i1 %7
}

; Function Attrs: noinline nounwind uwtable
define dso_local void @kv_store_int_destory(ptr noundef %0) local_unnamed_addr #2 {
  tail call void @kv_store_destroy(ptr noundef %0)
  ret void
}

; Function Attrs: noinline nounwind uwtable
define dso_local noundef i32 @main(i32 noundef %0, ptr nocapture noundef readnone %1) local_unnamed_addr #2 {
  %3 = alloca %struct.kv_store_int, align 8
  call void @llvm.lifetime.start.p0(i64 8176, ptr nonnull %3) #11
  call void @kv_store_int_init(ptr noundef nonnull %3)
  br label %5

4:                                                ; preds = %5
  call void @kv_store_int_dump(ptr noundef nonnull %3)
  call void @kv_store_int_destory(ptr noundef nonnull %3)
  call void @llvm.lifetime.end.p0(i64 8176, ptr nonnull %3) #11
  ret i32 0

5:                                                ; preds = %2, %5
  %6 = phi i64 [ 0, %2 ], [ %8, %5 ]
  %7 = trunc i64 %6 to i32
  %8 = add nuw nsw i64 %6, 1
  %9 = trunc i64 %8 to i32
  call void @kv_store_int_insert(ptr noundef nonnull %3, i32 noundef %7, i32 noundef %9)
  %10 = icmp eq i64 %8, 1024
  br i1 %10, label %4, label %5, !llvm.loop !30
}

; Function Attrs: noinline nounwind uwtable
define internal noalias noundef ptr @kv_store_int_alloc(ptr nocapture noundef readonly %0) #2 {
  %2 = tail call noalias dereferenceable_or_null(16) ptr @malloc(i64 noundef 16) #12
  %3 = icmp eq ptr %2, null
  br i1 %3, label %4, label %5

4:                                                ; preds = %1
  tail call void @abort() #13
  unreachable

5:                                                ; preds = %1
  %6 = load i32, ptr %0, align 4, !tbaa !22
  %7 = getelementptr inbounds %struct.kv_store_int_node, ptr %2, i64 0, i32 1
  store i32 %6, ptr %7, align 8, !tbaa !26
  %8 = getelementptr inbounds %struct.kv_store_int_entry, ptr %0, i64 0, i32 1
  %9 = load i32, ptr %8, align 4, !tbaa !25
  %10 = getelementptr inbounds %struct.kv_store_int_node, ptr %2, i64 0, i32 2
  store i32 %9, ptr %10, align 4, !tbaa !28
  ret ptr %2
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define internal i64 @kv_store_int_hash(ptr nocapture noundef readonly %0) #5 {
  %2 = getelementptr inbounds %struct.kv_store_int_node, ptr %0, i64 0, i32 1
  %3 = load i32, ptr %2, align 8, !tbaa !26
  %4 = sext i32 %3 to i64
  ret i64 %4
}

; Function Attrs: mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable
define internal zeroext i1 @kv_store_int_eq(ptr nocapture noundef readonly %0, ptr nocapture noundef readonly %1) #5 {
  %3 = getelementptr inbounds %struct.kv_store_int_node, ptr %0, i64 0, i32 1
  %4 = load i32, ptr %3, align 8, !tbaa !26
  %5 = load i32, ptr %1, align 4, !tbaa !22
  %6 = icmp eq i32 %4, %5
  ret i1 %6
}

; Function Attrs: mustprogress noinline nounwind willreturn memory(argmem: readwrite, inaccessiblemem: readwrite) uwtable
define internal void @kv_store_int_free(ptr nocapture noundef %0) #6 {
  tail call void @free(ptr noundef %0) #11
  ret void
}

; Function Attrs: mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite)
declare noalias noundef ptr @malloc(i64 noundef) local_unnamed_addr #7

; Function Attrs: cold noreturn nounwind
declare void @abort() local_unnamed_addr #8

; Function Attrs: mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite)
declare void @free(ptr allocptr nocapture noundef) local_unnamed_addr #9

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #10

attributes #0 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: write) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #2 = { noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #4 = { nofree noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { mustprogress nofree noinline norecurse nosync nounwind willreturn memory(argmem: read) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { mustprogress noinline nounwind willreturn memory(argmem: readwrite, inaccessiblemem: readwrite) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #7 = { mustprogress nofree nounwind willreturn allockind("alloc,uninitialized") allocsize(0) memory(inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #8 = { cold noreturn nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #9 = { mustprogress nounwind willreturn allockind("free") memory(argmem: readwrite, inaccessiblemem: readwrite) "alloc-family"="malloc" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #10 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #11 = { nounwind }
attributes #12 = { nounwind allocsize(0) }
attributes #13 = { cold noreturn nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!5 = !{!6, !9, i64 8168}
!6 = !{!"kv_store", !7, i64 0, !9, i64 8168}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = !{!"any pointer", !7, i64 0}
!10 = !{!11, !9, i64 0}
!11 = !{!"kv_store_ops", !9, i64 0, !9, i64 8, !9, i64 16, !9, i64 24}
!12 = !{!11, !9, i64 8}
!13 = !{!9, !9, i64 0}
!14 = !{!15, !9, i64 0}
!15 = !{!"kv_store_node", !9, i64 0}
!16 = !{!11, !9, i64 16}
!17 = distinct !{!17, !18}
!18 = !{!"llvm.loop.mustprogress"}
!19 = distinct !{!19, !18}
!20 = distinct !{!20, !18}
!21 = !{!11, !9, i64 24}
!22 = !{!23, !24, i64 0}
!23 = !{!"kv_store_int_entry", !24, i64 0, !24, i64 4}
!24 = !{!"int", !7, i64 0}
!25 = !{!23, !24, i64 4}
!26 = !{!27, !24, i64 8}
!27 = !{!"kv_store_int_node", !15, i64 0, !24, i64 8, !24, i64 12}
!28 = !{!27, !24, i64 12}
!29 = !{!24, !24, i64 0}
!30 = distinct !{!30, !18}
