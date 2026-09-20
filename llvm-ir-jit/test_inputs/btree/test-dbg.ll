; ModuleID = 'btree/test.c'
source_filename = "btree/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.btree_ops = type { ptr, ptr, ptr }
%struct.btree = type { ptr, ptr }
%struct.btree_node = type { ptr, ptr, ptr }
%struct.btree_int_node = type { %struct.btree_node, i32 }

@main.values = internal global [1024 x i32] zeroinitializer, align 16, !dbg !0
@BTREE_INT_OPS = internal constant %struct.btree_ops { ptr @btree_int_alloc, ptr @btree_int_cmp, ptr @btree_int_free }, align 8, !dbg !28
@.str = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1, !dbg !47

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @btree_init(ptr noundef %0, ptr noundef %1) #0 !dbg !64 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !73, metadata !DIExpression()), !dbg !74
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !75, metadata !DIExpression()), !dbg !76
  %5 = load ptr, ptr %3, align 8, !dbg !77
  %6 = getelementptr inbounds %struct.btree, ptr %5, i32 0, i32 0, !dbg !78
  store ptr null, ptr %6, align 8, !dbg !79
  %7 = load ptr, ptr %4, align 8, !dbg !80
  %8 = load ptr, ptr %3, align 8, !dbg !81
  %9 = getelementptr inbounds %struct.btree, ptr %8, i32 0, i32 1, !dbg !82
  store ptr %7, ptr %9, align 8, !dbg !83
  ret void, !dbg !84
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @btree_insert(ptr noundef %0, ptr noundef %1) #0 !dbg !85 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !88, metadata !DIExpression()), !dbg !89
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !90, metadata !DIExpression()), !dbg !91
  call void @llvm.dbg.declare(metadata ptr %5, metadata !92, metadata !DIExpression()), !dbg !93
  %8 = load ptr, ptr %3, align 8, !dbg !94
  %9 = getelementptr inbounds %struct.btree, ptr %8, i32 0, i32 1, !dbg !95
  %10 = load ptr, ptr %9, align 8, !dbg !95
  %11 = getelementptr inbounds %struct.btree_ops, ptr %10, i32 0, i32 0, !dbg !96
  %12 = load ptr, ptr %11, align 8, !dbg !96
  %13 = load ptr, ptr %4, align 8, !dbg !97
  %14 = call ptr %12(ptr noundef %13), !dbg !94
  store ptr %14, ptr %5, align 8, !dbg !93
  %15 = load ptr, ptr %5, align 8, !dbg !98
  %16 = getelementptr inbounds %struct.btree_node, ptr %15, i32 0, i32 0, !dbg !99
  store ptr null, ptr %16, align 8, !dbg !100
  %17 = load ptr, ptr %5, align 8, !dbg !101
  %18 = getelementptr inbounds %struct.btree_node, ptr %17, i32 0, i32 1, !dbg !102
  store ptr null, ptr %18, align 8, !dbg !103
  %19 = load ptr, ptr %5, align 8, !dbg !104
  %20 = getelementptr inbounds %struct.btree_node, ptr %19, i32 0, i32 2, !dbg !105
  store ptr null, ptr %20, align 8, !dbg !106
  %21 = load ptr, ptr %3, align 8, !dbg !107
  %22 = getelementptr inbounds %struct.btree, ptr %21, i32 0, i32 0, !dbg !109
  %23 = load ptr, ptr %22, align 8, !dbg !109
  %24 = icmp eq ptr %23, null, !dbg !110
  br i1 %24, label %25, label %29, !dbg !111

25:                                               ; preds = %2
  %26 = load ptr, ptr %5, align 8, !dbg !112
  %27 = load ptr, ptr %3, align 8, !dbg !114
  %28 = getelementptr inbounds %struct.btree, ptr %27, i32 0, i32 0, !dbg !115
  store ptr %26, ptr %28, align 8, !dbg !116
  br label %65, !dbg !117

29:                                               ; preds = %2
  call void @llvm.dbg.declare(metadata ptr %6, metadata !118, metadata !DIExpression()), !dbg !121
  %30 = load ptr, ptr %3, align 8, !dbg !122
  %31 = getelementptr inbounds %struct.btree, ptr %30, i32 0, i32 0, !dbg !123
  store ptr %31, ptr %6, align 8, !dbg !121
  br label %32, !dbg !124

32:                                               ; preds = %29, %62
  call void @llvm.dbg.declare(metadata ptr %7, metadata !125, metadata !DIExpression()), !dbg !127
  store ptr null, ptr %7, align 8, !dbg !127
  %33 = load ptr, ptr %3, align 8, !dbg !128
  %34 = getelementptr inbounds %struct.btree, ptr %33, i32 0, i32 1, !dbg !130
  %35 = load ptr, ptr %34, align 8, !dbg !130
  %36 = getelementptr inbounds %struct.btree_ops, ptr %35, i32 0, i32 1, !dbg !131
  %37 = load ptr, ptr %36, align 8, !dbg !131
  %38 = load ptr, ptr %6, align 8, !dbg !132
  %39 = load ptr, ptr %38, align 8, !dbg !133
  %40 = load ptr, ptr %5, align 8, !dbg !134
  %41 = call i32 %37(ptr noundef %39, ptr noundef %40), !dbg !128
  %42 = icmp sgt i32 %41, 0, !dbg !135
  br i1 %42, label %43, label %47, !dbg !136

43:                                               ; preds = %32
  %44 = load ptr, ptr %6, align 8, !dbg !137
  %45 = load ptr, ptr %44, align 8, !dbg !139
  %46 = getelementptr inbounds %struct.btree_node, ptr %45, i32 0, i32 2, !dbg !140
  store ptr %46, ptr %7, align 8, !dbg !141
  br label %51, !dbg !142

47:                                               ; preds = %32
  %48 = load ptr, ptr %6, align 8, !dbg !143
  %49 = load ptr, ptr %48, align 8, !dbg !145
  %50 = getelementptr inbounds %struct.btree_node, ptr %49, i32 0, i32 1, !dbg !146
  store ptr %50, ptr %7, align 8, !dbg !147
  br label %51

51:                                               ; preds = %47, %43
  %52 = load ptr, ptr %7, align 8, !dbg !148
  %53 = load ptr, ptr %52, align 8, !dbg !150
  %54 = icmp eq ptr %53, null, !dbg !151
  br i1 %54, label %55, label %62, !dbg !152

55:                                               ; preds = %51
  %56 = load ptr, ptr %5, align 8, !dbg !153
  %57 = load ptr, ptr %7, align 8, !dbg !155
  store ptr %56, ptr %57, align 8, !dbg !156
  %58 = load ptr, ptr %6, align 8, !dbg !157
  %59 = load ptr, ptr %58, align 8, !dbg !158
  %60 = load ptr, ptr %5, align 8, !dbg !159
  %61 = getelementptr inbounds %struct.btree_node, ptr %60, i32 0, i32 0, !dbg !160
  store ptr %59, ptr %61, align 8, !dbg !161
  br label %64, !dbg !162

62:                                               ; preds = %51
  %63 = load ptr, ptr %7, align 8, !dbg !163
  store ptr %63, ptr %6, align 8, !dbg !164
  br label %32, !dbg !124, !llvm.loop !165

64:                                               ; preds = %55
  br label %65

65:                                               ; preds = %64, %25
  ret void, !dbg !167
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @btree_iter(ptr noundef %0, ptr noundef %1) #0 !dbg !168 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !171, metadata !DIExpression()), !dbg !172
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !173, metadata !DIExpression()), !dbg !174
  %5 = load ptr, ptr %3, align 8, !dbg !175
  %6 = getelementptr inbounds %struct.btree, ptr %5, i32 0, i32 0, !dbg !177
  %7 = load ptr, ptr %6, align 8, !dbg !177
  %8 = icmp eq ptr %7, null, !dbg !178
  br i1 %8, label %9, label %10, !dbg !179

9:                                                ; preds = %2
  br label %15, !dbg !180

10:                                               ; preds = %2
  %11 = load ptr, ptr %3, align 8, !dbg !182
  %12 = getelementptr inbounds %struct.btree, ptr %11, i32 0, i32 0, !dbg !183
  %13 = load ptr, ptr %12, align 8, !dbg !183
  %14 = load ptr, ptr %4, align 8, !dbg !184
  call void @btree_node_iter(ptr noundef %13, ptr noundef %14), !dbg !185
  br label %15, !dbg !186

15:                                               ; preds = %10, %9
  ret void, !dbg !186
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @btree_node_iter(ptr noundef %0, ptr noundef %1) #0 !dbg !187 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !190, metadata !DIExpression()), !dbg !191
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !192, metadata !DIExpression()), !dbg !193
  %5 = load ptr, ptr %3, align 8, !dbg !194
  %6 = getelementptr inbounds %struct.btree_node, ptr %5, i32 0, i32 1, !dbg !196
  %7 = load ptr, ptr %6, align 8, !dbg !196
  %8 = icmp ne ptr %7, null, !dbg !194
  br i1 %8, label %9, label %14, !dbg !197

9:                                                ; preds = %2
  %10 = load ptr, ptr %3, align 8, !dbg !198
  %11 = getelementptr inbounds %struct.btree_node, ptr %10, i32 0, i32 1, !dbg !200
  %12 = load ptr, ptr %11, align 8, !dbg !200
  %13 = load ptr, ptr %4, align 8, !dbg !201
  call void @btree_node_iter(ptr noundef %12, ptr noundef %13), !dbg !202
  br label %14, !dbg !203

14:                                               ; preds = %9, %2
  %15 = load ptr, ptr %4, align 8, !dbg !204
  %16 = load ptr, ptr %3, align 8, !dbg !205
  call void %15(ptr noundef %16), !dbg !204
  %17 = load ptr, ptr %3, align 8, !dbg !206
  %18 = getelementptr inbounds %struct.btree_node, ptr %17, i32 0, i32 2, !dbg !208
  %19 = load ptr, ptr %18, align 8, !dbg !208
  %20 = icmp ne ptr %19, null, !dbg !206
  br i1 %20, label %21, label %26, !dbg !209

21:                                               ; preds = %14
  %22 = load ptr, ptr %3, align 8, !dbg !210
  %23 = getelementptr inbounds %struct.btree_node, ptr %22, i32 0, i32 2, !dbg !212
  %24 = load ptr, ptr %23, align 8, !dbg !212
  %25 = load ptr, ptr %4, align 8, !dbg !213
  call void @btree_node_iter(ptr noundef %24, ptr noundef %25), !dbg !214
  br label %26, !dbg !215

26:                                               ; preds = %21, %14
  ret void, !dbg !216
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @btree_destroy(ptr noundef %0) #0 !dbg !217 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !220, metadata !DIExpression()), !dbg !221
  %3 = load ptr, ptr %2, align 8, !dbg !222
  %4 = load ptr, ptr %2, align 8, !dbg !223
  %5 = getelementptr inbounds %struct.btree, ptr %4, i32 0, i32 1, !dbg !224
  %6 = load ptr, ptr %5, align 8, !dbg !224
  %7 = getelementptr inbounds %struct.btree_ops, ptr %6, i32 0, i32 2, !dbg !225
  %8 = load ptr, ptr %7, align 8, !dbg !225
  call void @btree_iter(ptr noundef %3, ptr noundef %8), !dbg !226
  %9 = load ptr, ptr %2, align 8, !dbg !227
  %10 = getelementptr inbounds %struct.btree, ptr %9, i32 0, i32 0, !dbg !228
  store ptr null, ptr %10, align 8, !dbg !229
  ret void, !dbg !230
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !2 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca %struct.btree, align 8
  %8 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !231, metadata !DIExpression()), !dbg !232
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !233, metadata !DIExpression()), !dbg !234
  %9 = load i32, ptr %4, align 4, !dbg !235
  %10 = load ptr, ptr %5, align 8, !dbg !236
  call void @srand(i32 noundef 42) #6, !dbg !237
  call void @llvm.dbg.declare(metadata ptr %6, metadata !238, metadata !DIExpression()), !dbg !243
  store i64 0, ptr %6, align 8, !dbg !243
  br label %11, !dbg !244

11:                                               ; preds = %18, %2
  %12 = load i64, ptr %6, align 8, !dbg !245
  %13 = icmp ult i64 %12, 1024, !dbg !247
  br i1 %13, label %14, label %21, !dbg !248

14:                                               ; preds = %11
  %15 = call i32 @rand() #6, !dbg !249
  %16 = load i64, ptr %6, align 8, !dbg !251
  %17 = getelementptr inbounds [1024 x i32], ptr @main.values, i64 0, i64 %16, !dbg !252
  store i32 %15, ptr %17, align 4, !dbg !253
  br label %18, !dbg !254

18:                                               ; preds = %14
  %19 = load i64, ptr %6, align 8, !dbg !255
  %20 = add i64 %19, 1, !dbg !255
  store i64 %20, ptr %6, align 8, !dbg !255
  br label %11, !dbg !256, !llvm.loop !257

21:                                               ; preds = %11
  call void @llvm.dbg.declare(metadata ptr %7, metadata !260, metadata !DIExpression()), !dbg !261
  call void @btree_init(ptr noundef %7, ptr noundef @BTREE_INT_OPS), !dbg !262
  call void @llvm.dbg.declare(metadata ptr %8, metadata !263, metadata !DIExpression()), !dbg !265
  store i64 0, ptr %8, align 8, !dbg !265
  br label %22, !dbg !266

22:                                               ; preds = %28, %21
  %23 = load i64, ptr %8, align 8, !dbg !267
  %24 = icmp ult i64 %23, 1024, !dbg !269
  br i1 %24, label %25, label %31, !dbg !270

25:                                               ; preds = %22
  %26 = load i64, ptr %8, align 8, !dbg !271
  %27 = getelementptr inbounds [1024 x i32], ptr @main.values, i64 0, i64 %26, !dbg !273
  call void @btree_insert(ptr noundef %7, ptr noundef %27), !dbg !274
  br label %28, !dbg !275

28:                                               ; preds = %25
  %29 = load i64, ptr %8, align 8, !dbg !276
  %30 = add i64 %29, 1, !dbg !276
  store i64 %30, ptr %8, align 8, !dbg !276
  br label %22, !dbg !277, !llvm.loop !278

31:                                               ; preds = %22
  call void @btree_iter(ptr noundef %7, ptr noundef @btree_int_iter_print), !dbg !280
  call void @btree_destroy(ptr noundef %7), !dbg !281
  ret i32 0, !dbg !282
}

; Function Attrs: nounwind
declare void @srand(i32 noundef) #2

; Function Attrs: nounwind
declare i32 @rand() #2

; Function Attrs: noinline nounwind optnone uwtable
define internal void @btree_int_iter_print(ptr noundef %0) #0 !dbg !283 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !284, metadata !DIExpression()), !dbg !285
  call void @llvm.dbg.declare(metadata ptr %3, metadata !286, metadata !DIExpression()), !dbg !287
  %4 = load ptr, ptr %2, align 8, !dbg !288
  store ptr %4, ptr %3, align 8, !dbg !287
  %5 = load ptr, ptr %3, align 8, !dbg !289
  %6 = getelementptr inbounds %struct.btree_int_node, ptr %5, i32 0, i32 1, !dbg !290
  %7 = load i32, ptr %6, align 8, !dbg !290
  %8 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %7), !dbg !291
  ret void, !dbg !292
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @btree_int_alloc(ptr noundef %0) #0 !dbg !293 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !294, metadata !DIExpression()), !dbg !295
  call void @llvm.dbg.declare(metadata ptr %3, metadata !296, metadata !DIExpression()), !dbg !298
  %4 = call noalias ptr @malloc(i64 noundef 32) #7, !dbg !299
  store ptr %4, ptr %3, align 8, !dbg !298
  %5 = load ptr, ptr %3, align 8, !dbg !300
  %6 = icmp eq ptr %5, null, !dbg !302
  br i1 %6, label %7, label %8, !dbg !303

7:                                                ; preds = %1
  call void @abort() #8, !dbg !304
  unreachable, !dbg !304

8:                                                ; preds = %1
  %9 = load ptr, ptr %2, align 8, !dbg !306
  %10 = load i32, ptr %9, align 4, !dbg !307
  %11 = load ptr, ptr %3, align 8, !dbg !308
  %12 = getelementptr inbounds %struct.btree_int_node, ptr %11, i32 0, i32 1, !dbg !309
  store i32 %10, ptr %12, align 8, !dbg !310
  %13 = load ptr, ptr %3, align 8, !dbg !311
  %14 = getelementptr inbounds %struct.btree_int_node, ptr %13, i32 0, i32 0, !dbg !312
  ret ptr %14, !dbg !313
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @btree_int_cmp(ptr noundef %0, ptr noundef %1) #0 !dbg !314 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !315, metadata !DIExpression()), !dbg !316
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !317, metadata !DIExpression()), !dbg !318
  call void @llvm.dbg.declare(metadata ptr %5, metadata !319, metadata !DIExpression()), !dbg !320
  %7 = load ptr, ptr %3, align 8, !dbg !321
  store ptr %7, ptr %5, align 8, !dbg !320
  call void @llvm.dbg.declare(metadata ptr %6, metadata !322, metadata !DIExpression()), !dbg !323
  %8 = load ptr, ptr %4, align 8, !dbg !324
  store ptr %8, ptr %6, align 8, !dbg !323
  %9 = load ptr, ptr %5, align 8, !dbg !325
  %10 = getelementptr inbounds %struct.btree_int_node, ptr %9, i32 0, i32 1, !dbg !326
  %11 = load i32, ptr %10, align 8, !dbg !326
  %12 = load ptr, ptr %6, align 8, !dbg !327
  %13 = getelementptr inbounds %struct.btree_int_node, ptr %12, i32 0, i32 1, !dbg !328
  %14 = load i32, ptr %13, align 8, !dbg !328
  %15 = icmp slt i32 %11, %14, !dbg !329
  %16 = zext i1 %15 to i32, !dbg !329
  ret i32 %16, !dbg !330
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @btree_int_free(ptr noundef %0) #0 !dbg !331 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !332, metadata !DIExpression()), !dbg !333
  %3 = load ptr, ptr %2, align 8, !dbg !334
  call void @free(ptr noundef %3) #6, !dbg !335
  ret void, !dbg !336
}

; Function Attrs: nounwind allocsize(0)
declare noalias ptr @malloc(i64 noundef) #3

; Function Attrs: cold noreturn nounwind
declare void @abort() #4

; Function Attrs: nounwind
declare void @free(ptr noundef) #2

declare i32 @printf(ptr noundef, ...) #5

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { nounwind allocsize(0) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { cold noreturn nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { nounwind }
attributes #7 = { nounwind allocsize(0) }
attributes #8 = { cold noreturn nounwind }

!llvm.dbg.cu = !{!10}
!llvm.module.flags = !{!56, !57, !58, !59, !60, !61, !62}
!llvm.ident = !{!63}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "values", scope: !2, file: !3, line: 198, type: !53, isLocal: true, isDefinition: true)
!2 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 186, type: !4, scopeLine: 187, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !10, retainedNodes: !52)
!3 = !DIFile(filename: "btree/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "5940fbba66e4dcd77d474aacdfdf798c")
!4 = !DISubroutineType(types: !5)
!5 = !{!6, !6, !7}
!6 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!7 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !8, size: 64)
!8 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !9, size: 64)
!9 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!10 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !11, globals: !27, splitDebugInlining: false, nameTableKind: None)
!11 = !{!12, !13, !15}
!12 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!13 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !14, size: 64)
!14 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !6)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !17)
!17 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "btree_int_node", file: !3, line: 43, size: 256, elements: !18)
!18 = !{!19, !26}
!19 = !DIDerivedType(tag: DW_TAG_member, name: "node", scope: !17, file: !3, line: 44, baseType: !20, size: 192)
!20 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "btree_node", file: !3, line: 32, size: 192, elements: !21)
!21 = !{!22, !24, !25}
!22 = !DIDerivedType(tag: DW_TAG_member, name: "parent", scope: !20, file: !3, line: 33, baseType: !23, size: 64)
!23 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !20, size: 64)
!24 = !DIDerivedType(tag: DW_TAG_member, name: "left", scope: !20, file: !3, line: 34, baseType: !23, size: 64, offset: 64)
!25 = !DIDerivedType(tag: DW_TAG_member, name: "right", scope: !20, file: !3, line: 35, baseType: !23, size: 64, offset: 128)
!26 = !DIDerivedType(tag: DW_TAG_member, name: "value", scope: !17, file: !3, line: 45, baseType: !6, size: 32, offset: 192)
!27 = !{!0, !28, !47}
!28 = !DIGlobalVariableExpression(var: !29, expr: !DIExpression())
!29 = distinct !DIGlobalVariable(name: "BTREE_INT_OPS", scope: !10, file: !3, line: 129, type: !30, isLocal: true, isDefinition: true)
!30 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !31)
!31 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "btree_ops", file: !3, line: 22, size: 192, elements: !32)
!32 = !{!33, !37, !43}
!33 = !DIDerivedType(tag: DW_TAG_member, name: "alloc", scope: !31, file: !3, line: 23, baseType: !34, size: 64)
!34 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !35, size: 64)
!35 = !DISubroutineType(types: !36)
!36 = !{!23, !12}
!37 = !DIDerivedType(tag: DW_TAG_member, name: "cmp", scope: !31, file: !3, line: 24, baseType: !38, size: 64, offset: 64)
!38 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !39, size: 64)
!39 = !DISubroutineType(types: !40)
!40 = !{!6, !41, !41}
!41 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !42, size: 64)
!42 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !20)
!43 = !DIDerivedType(tag: DW_TAG_member, name: "free", scope: !31, file: !3, line: 25, baseType: !44, size: 64, offset: 128)
!44 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !45, size: 64)
!45 = !DISubroutineType(types: !46)
!46 = !{null, !23}
!47 = !DIGlobalVariableExpression(var: !48, expr: !DIExpression())
!48 = distinct !DIGlobalVariable(scope: null, file: !3, line: 115, type: !49, isLocal: true, isDefinition: true)
!49 = !DICompositeType(tag: DW_TAG_array_type, baseType: !9, size: 32, elements: !50)
!50 = !{!51}
!51 = !DISubrange(count: 4)
!52 = !{}
!53 = !DICompositeType(tag: DW_TAG_array_type, baseType: !6, size: 32768, elements: !54)
!54 = !{!55}
!55 = !DISubrange(count: 1024)
!56 = !{i32 7, !"Dwarf Version", i32 5}
!57 = !{i32 2, !"Debug Info Version", i32 3}
!58 = !{i32 1, !"wchar_size", i32 4}
!59 = !{i32 8, !"PIC Level", i32 2}
!60 = !{i32 7, !"PIE Level", i32 2}
!61 = !{i32 7, !"uwtable", i32 2}
!62 = !{i32 7, !"frame-pointer", i32 2}
!63 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!64 = distinct !DISubprogram(name: "btree_init", scope: !3, file: !3, line: 38, type: !65, scopeLine: 38, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !10, retainedNodes: !52)
!65 = !DISubroutineType(types: !66)
!66 = !{null, !67, !72}
!67 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !68, size: 64)
!68 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "btree", file: !3, line: 27, size: 128, elements: !69)
!69 = !{!70, !71}
!70 = !DIDerivedType(tag: DW_TAG_member, name: "root", scope: !68, file: !3, line: 28, baseType: !23, size: 64)
!71 = !DIDerivedType(tag: DW_TAG_member, name: "ops", scope: !68, file: !3, line: 29, baseType: !72, size: 64, offset: 64)
!72 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !30, size: 64)
!73 = !DILocalVariable(name: "tree", arg: 1, scope: !64, file: !3, line: 38, type: !67)
!74 = !DILocation(line: 38, column: 31, scope: !64)
!75 = !DILocalVariable(name: "ops", arg: 2, scope: !64, file: !3, line: 38, type: !72)
!76 = !DILocation(line: 38, column: 61, scope: !64)
!77 = !DILocation(line: 39, column: 2, scope: !64)
!78 = !DILocation(line: 39, column: 8, scope: !64)
!79 = !DILocation(line: 39, column: 13, scope: !64)
!80 = !DILocation(line: 40, column: 14, scope: !64)
!81 = !DILocation(line: 40, column: 2, scope: !64)
!82 = !DILocation(line: 40, column: 8, scope: !64)
!83 = !DILocation(line: 40, column: 12, scope: !64)
!84 = !DILocation(line: 41, column: 1, scope: !64)
!85 = distinct !DISubprogram(name: "btree_insert", scope: !3, file: !3, line: 48, type: !86, scopeLine: 48, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !10, retainedNodes: !52)
!86 = !DISubroutineType(types: !87)
!87 = !{null, !67, !12}
!88 = !DILocalVariable(name: "tree", arg: 1, scope: !85, file: !3, line: 48, type: !67)
!89 = !DILocation(line: 48, column: 33, scope: !85)
!90 = !DILocalVariable(name: "value", arg: 2, scope: !85, file: !3, line: 48, type: !12)
!91 = !DILocation(line: 48, column: 45, scope: !85)
!92 = !DILocalVariable(name: "node", scope: !85, file: !3, line: 49, type: !23)
!93 = !DILocation(line: 49, column: 21, scope: !85)
!94 = !DILocation(line: 49, column: 28, scope: !85)
!95 = !DILocation(line: 49, column: 34, scope: !85)
!96 = !DILocation(line: 49, column: 39, scope: !85)
!97 = !DILocation(line: 49, column: 45, scope: !85)
!98 = !DILocation(line: 50, column: 2, scope: !85)
!99 = !DILocation(line: 50, column: 8, scope: !85)
!100 = !DILocation(line: 50, column: 15, scope: !85)
!101 = !DILocation(line: 51, column: 2, scope: !85)
!102 = !DILocation(line: 51, column: 8, scope: !85)
!103 = !DILocation(line: 51, column: 13, scope: !85)
!104 = !DILocation(line: 52, column: 2, scope: !85)
!105 = !DILocation(line: 52, column: 8, scope: !85)
!106 = !DILocation(line: 52, column: 14, scope: !85)
!107 = !DILocation(line: 53, column: 6, scope: !108)
!108 = distinct !DILexicalBlock(scope: !85, file: !3, line: 53, column: 6)
!109 = !DILocation(line: 53, column: 12, scope: !108)
!110 = !DILocation(line: 53, column: 17, scope: !108)
!111 = !DILocation(line: 53, column: 6, scope: !85)
!112 = !DILocation(line: 54, column: 16, scope: !113)
!113 = distinct !DILexicalBlock(scope: !108, file: !3, line: 53, column: 26)
!114 = !DILocation(line: 54, column: 3, scope: !113)
!115 = !DILocation(line: 54, column: 9, scope: !113)
!116 = !DILocation(line: 54, column: 14, scope: !113)
!117 = !DILocation(line: 55, column: 2, scope: !113)
!118 = !DILocalVariable(name: "drag", scope: !119, file: !3, line: 56, type: !120)
!119 = distinct !DILexicalBlock(scope: !108, file: !3, line: 55, column: 9)
!120 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !23, size: 64)
!121 = !DILocation(line: 56, column: 23, scope: !119)
!122 = !DILocation(line: 56, column: 31, scope: !119)
!123 = !DILocation(line: 56, column: 37, scope: !119)
!124 = !DILocation(line: 57, column: 3, scope: !119)
!125 = !DILocalVariable(name: "drag_next", scope: !126, file: !3, line: 58, type: !120)
!126 = distinct !DILexicalBlock(scope: !119, file: !3, line: 57, column: 13)
!127 = !DILocation(line: 58, column: 24, scope: !126)
!128 = !DILocation(line: 59, column: 8, scope: !129)
!129 = distinct !DILexicalBlock(scope: !126, file: !3, line: 59, column: 8)
!130 = !DILocation(line: 59, column: 14, scope: !129)
!131 = !DILocation(line: 59, column: 19, scope: !129)
!132 = !DILocation(line: 59, column: 24, scope: !129)
!133 = !DILocation(line: 59, column: 23, scope: !129)
!134 = !DILocation(line: 59, column: 30, scope: !129)
!135 = !DILocation(line: 59, column: 36, scope: !129)
!136 = !DILocation(line: 59, column: 8, scope: !126)
!137 = !DILocation(line: 60, column: 20, scope: !138)
!138 = distinct !DILexicalBlock(scope: !129, file: !3, line: 59, column: 41)
!139 = !DILocation(line: 60, column: 19, scope: !138)
!140 = !DILocation(line: 60, column: 27, scope: !138)
!141 = !DILocation(line: 60, column: 15, scope: !138)
!142 = !DILocation(line: 61, column: 4, scope: !138)
!143 = !DILocation(line: 62, column: 20, scope: !144)
!144 = distinct !DILexicalBlock(scope: !129, file: !3, line: 61, column: 11)
!145 = !DILocation(line: 62, column: 19, scope: !144)
!146 = !DILocation(line: 62, column: 27, scope: !144)
!147 = !DILocation(line: 62, column: 15, scope: !144)
!148 = !DILocation(line: 65, column: 9, scope: !149)
!149 = distinct !DILexicalBlock(scope: !126, file: !3, line: 65, column: 8)
!150 = !DILocation(line: 65, column: 8, scope: !149)
!151 = !DILocation(line: 65, column: 19, scope: !149)
!152 = !DILocation(line: 65, column: 8, scope: !126)
!153 = !DILocation(line: 66, column: 18, scope: !154)
!154 = distinct !DILexicalBlock(scope: !149, file: !3, line: 65, column: 28)
!155 = !DILocation(line: 66, column: 6, scope: !154)
!156 = !DILocation(line: 66, column: 16, scope: !154)
!157 = !DILocation(line: 67, column: 21, scope: !154)
!158 = !DILocation(line: 67, column: 20, scope: !154)
!159 = !DILocation(line: 67, column: 5, scope: !154)
!160 = !DILocation(line: 67, column: 11, scope: !154)
!161 = !DILocation(line: 67, column: 18, scope: !154)
!162 = !DILocation(line: 68, column: 5, scope: !154)
!163 = !DILocation(line: 71, column: 11, scope: !126)
!164 = !DILocation(line: 71, column: 9, scope: !126)
!165 = distinct !{!165, !124, !166}
!166 = !DILocation(line: 72, column: 3, scope: !119)
!167 = !DILocation(line: 74, column: 1, scope: !85)
!168 = distinct !DISubprogram(name: "btree_iter", scope: !3, file: !3, line: 88, type: !169, scopeLine: 88, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !10, retainedNodes: !52)
!169 = !DISubroutineType(types: !170)
!170 = !{null, !67, !44}
!171 = !DILocalVariable(name: "tree", arg: 1, scope: !168, file: !3, line: 88, type: !67)
!172 = !DILocation(line: 88, column: 31, scope: !168)
!173 = !DILocalVariable(name: "iter", arg: 2, scope: !168, file: !3, line: 88, type: !44)
!174 = !DILocation(line: 88, column: 44, scope: !168)
!175 = !DILocation(line: 89, column: 6, scope: !176)
!176 = distinct !DILexicalBlock(scope: !168, file: !3, line: 89, column: 6)
!177 = !DILocation(line: 89, column: 12, scope: !176)
!178 = !DILocation(line: 89, column: 17, scope: !176)
!179 = !DILocation(line: 89, column: 6, scope: !168)
!180 = !DILocation(line: 90, column: 3, scope: !181)
!181 = distinct !DILexicalBlock(scope: !176, file: !3, line: 89, column: 26)
!182 = !DILocation(line: 93, column: 18, scope: !168)
!183 = !DILocation(line: 93, column: 24, scope: !168)
!184 = !DILocation(line: 93, column: 30, scope: !168)
!185 = !DILocation(line: 93, column: 2, scope: !168)
!186 = !DILocation(line: 94, column: 1, scope: !168)
!187 = distinct !DISubprogram(name: "btree_node_iter", scope: !3, file: !3, line: 76, type: !188, scopeLine: 76, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !10, retainedNodes: !52)
!188 = !DISubroutineType(types: !189)
!189 = !{null, !23, !44}
!190 = !DILocalVariable(name: "node", arg: 1, scope: !187, file: !3, line: 76, type: !23)
!191 = !DILocation(line: 76, column: 48, scope: !187)
!192 = !DILocalVariable(name: "iter", arg: 2, scope: !187, file: !3, line: 76, type: !44)
!193 = !DILocation(line: 76, column: 61, scope: !187)
!194 = !DILocation(line: 77, column: 6, scope: !195)
!195 = distinct !DILexicalBlock(scope: !187, file: !3, line: 77, column: 6)
!196 = !DILocation(line: 77, column: 12, scope: !195)
!197 = !DILocation(line: 77, column: 6, scope: !187)
!198 = !DILocation(line: 78, column: 19, scope: !199)
!199 = distinct !DILexicalBlock(scope: !195, file: !3, line: 77, column: 18)
!200 = !DILocation(line: 78, column: 25, scope: !199)
!201 = !DILocation(line: 78, column: 31, scope: !199)
!202 = !DILocation(line: 78, column: 3, scope: !199)
!203 = !DILocation(line: 79, column: 2, scope: !199)
!204 = !DILocation(line: 81, column: 2, scope: !187)
!205 = !DILocation(line: 81, column: 7, scope: !187)
!206 = !DILocation(line: 83, column: 6, scope: !207)
!207 = distinct !DILexicalBlock(scope: !187, file: !3, line: 83, column: 6)
!208 = !DILocation(line: 83, column: 12, scope: !207)
!209 = !DILocation(line: 83, column: 6, scope: !187)
!210 = !DILocation(line: 84, column: 19, scope: !211)
!211 = distinct !DILexicalBlock(scope: !207, file: !3, line: 83, column: 19)
!212 = !DILocation(line: 84, column: 25, scope: !211)
!213 = !DILocation(line: 84, column: 32, scope: !211)
!214 = !DILocation(line: 84, column: 3, scope: !211)
!215 = !DILocation(line: 85, column: 2, scope: !211)
!216 = !DILocation(line: 86, column: 1, scope: !187)
!217 = distinct !DISubprogram(name: "btree_destroy", scope: !3, file: !3, line: 96, type: !218, scopeLine: 96, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !10, retainedNodes: !52)
!218 = !DISubroutineType(types: !219)
!219 = !{null, !67}
!220 = !DILocalVariable(name: "tree", arg: 1, scope: !217, file: !3, line: 96, type: !67)
!221 = !DILocation(line: 96, column: 34, scope: !217)
!222 = !DILocation(line: 97, column: 13, scope: !217)
!223 = !DILocation(line: 97, column: 19, scope: !217)
!224 = !DILocation(line: 97, column: 25, scope: !217)
!225 = !DILocation(line: 97, column: 30, scope: !217)
!226 = !DILocation(line: 97, column: 2, scope: !217)
!227 = !DILocation(line: 99, column: 2, scope: !217)
!228 = !DILocation(line: 99, column: 8, scope: !217)
!229 = !DILocation(line: 99, column: 13, scope: !217)
!230 = !DILocation(line: 100, column: 1, scope: !217)
!231 = !DILocalVariable(name: "argc", arg: 1, scope: !2, file: !3, line: 186, type: !6)
!232 = !DILocation(line: 186, column: 15, scope: !2)
!233 = !DILocalVariable(name: "argv", arg: 2, scope: !2, file: !3, line: 186, type: !7)
!234 = !DILocation(line: 186, column: 27, scope: !2)
!235 = !DILocation(line: 188, column: 9, scope: !2)
!236 = !DILocation(line: 189, column: 9, scope: !2)
!237 = !DILocation(line: 199, column: 2, scope: !2)
!238 = !DILocalVariable(name: "i", scope: !239, file: !3, line: 200, type: !240)
!239 = distinct !DILexicalBlock(scope: !2, file: !3, line: 200, column: 2)
!240 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !241, line: 18, baseType: !242)
!241 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!242 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!243 = !DILocation(line: 200, column: 14, scope: !239)
!244 = !DILocation(line: 200, column: 7, scope: !239)
!245 = !DILocation(line: 200, column: 21, scope: !246)
!246 = distinct !DILexicalBlock(scope: !239, file: !3, line: 200, column: 2)
!247 = !DILocation(line: 200, column: 23, scope: !246)
!248 = !DILocation(line: 200, column: 2, scope: !239)
!249 = !DILocation(line: 201, column: 15, scope: !250)
!250 = distinct !DILexicalBlock(scope: !246, file: !3, line: 200, column: 42)
!251 = !DILocation(line: 201, column: 10, scope: !250)
!252 = !DILocation(line: 201, column: 3, scope: !250)
!253 = !DILocation(line: 201, column: 13, scope: !250)
!254 = !DILocation(line: 202, column: 2, scope: !250)
!255 = !DILocation(line: 200, column: 38, scope: !246)
!256 = !DILocation(line: 200, column: 2, scope: !246)
!257 = distinct !{!257, !248, !258, !259}
!258 = !DILocation(line: 202, column: 2, scope: !239)
!259 = !{!"llvm.loop.mustprogress"}
!260 = !DILocalVariable(name: "tree", scope: !2, file: !3, line: 204, type: !68)
!261 = !DILocation(line: 204, column: 15, scope: !2)
!262 = !DILocation(line: 205, column: 2, scope: !2)
!263 = !DILocalVariable(name: "i", scope: !264, file: !3, line: 206, type: !240)
!264 = distinct !DILexicalBlock(scope: !2, file: !3, line: 206, column: 2)
!265 = !DILocation(line: 206, column: 14, scope: !264)
!266 = !DILocation(line: 206, column: 7, scope: !264)
!267 = !DILocation(line: 206, column: 21, scope: !268)
!268 = distinct !DILexicalBlock(scope: !264, file: !3, line: 206, column: 2)
!269 = !DILocation(line: 206, column: 22, scope: !268)
!270 = !DILocation(line: 206, column: 2, scope: !264)
!271 = !DILocation(line: 207, column: 31, scope: !272)
!272 = distinct !DILexicalBlock(scope: !268, file: !3, line: 206, column: 41)
!273 = !DILocation(line: 207, column: 24, scope: !272)
!274 = !DILocation(line: 207, column: 3, scope: !272)
!275 = !DILocation(line: 208, column: 2, scope: !272)
!276 = !DILocation(line: 206, column: 37, scope: !268)
!277 = !DILocation(line: 206, column: 2, scope: !268)
!278 = distinct !{!278, !270, !279, !259}
!279 = !DILocation(line: 208, column: 2, scope: !264)
!280 = !DILocation(line: 210, column: 2, scope: !2)
!281 = !DILocation(line: 212, column: 2, scope: !2)
!282 = !DILocation(line: 215, column: 2, scope: !2)
!283 = distinct !DISubprogram(name: "btree_int_iter_print", scope: !3, file: !3, line: 113, type: !45, scopeLine: 113, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !10, retainedNodes: !52)
!284 = !DILocalVariable(name: "node", arg: 1, scope: !283, file: !3, line: 113, type: !23)
!285 = !DILocation(line: 113, column: 53, scope: !283)
!286 = !DILocalVariable(name: "int_node", scope: !283, file: !3, line: 114, type: !15)
!287 = !DILocation(line: 114, column: 31, scope: !283)
!288 = !DILocation(line: 114, column: 74, scope: !283)
!289 = !DILocation(line: 115, column: 17, scope: !283)
!290 = !DILocation(line: 115, column: 27, scope: !283)
!291 = !DILocation(line: 115, column: 2, scope: !283)
!292 = !DILocation(line: 116, column: 1, scope: !283)
!293 = distinct !DISubprogram(name: "btree_int_alloc", scope: !3, file: !3, line: 102, type: !35, scopeLine: 102, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !10, retainedNodes: !52)
!294 = !DILocalVariable(name: "value", arg: 1, scope: !293, file: !3, line: 102, type: !12)
!295 = !DILocation(line: 102, column: 49, scope: !293)
!296 = !DILocalVariable(name: "node", scope: !293, file: !3, line: 103, type: !297)
!297 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !17, size: 64)
!298 = !DILocation(line: 103, column: 25, scope: !293)
!299 = !DILocation(line: 103, column: 32, scope: !293)
!300 = !DILocation(line: 104, column: 6, scope: !301)
!301 = distinct !DILexicalBlock(scope: !293, file: !3, line: 104, column: 6)
!302 = !DILocation(line: 104, column: 11, scope: !301)
!303 = !DILocation(line: 104, column: 6, scope: !293)
!304 = !DILocation(line: 105, column: 3, scope: !305)
!305 = distinct !DILexicalBlock(scope: !301, file: !3, line: 104, column: 20)
!306 = !DILocation(line: 108, column: 32, scope: !293)
!307 = !DILocation(line: 108, column: 16, scope: !293)
!308 = !DILocation(line: 108, column: 2, scope: !293)
!309 = !DILocation(line: 108, column: 8, scope: !293)
!310 = !DILocation(line: 108, column: 14, scope: !293)
!311 = !DILocation(line: 110, column: 10, scope: !293)
!312 = !DILocation(line: 110, column: 16, scope: !293)
!313 = !DILocation(line: 110, column: 2, scope: !293)
!314 = distinct !DISubprogram(name: "btree_int_cmp", scope: !3, file: !3, line: 118, type: !39, scopeLine: 118, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !10, retainedNodes: !52)
!315 = !DILocalVariable(name: "a", arg: 1, scope: !314, file: !3, line: 118, type: !41)
!316 = !DILocation(line: 118, column: 51, scope: !314)
!317 = !DILocalVariable(name: "b", arg: 2, scope: !314, file: !3, line: 118, type: !41)
!318 = !DILocation(line: 118, column: 79, scope: !314)
!319 = !DILocalVariable(name: "_a", scope: !314, file: !3, line: 119, type: !15)
!320 = !DILocation(line: 119, column: 31, scope: !314)
!321 = !DILocation(line: 119, column: 68, scope: !314)
!322 = !DILocalVariable(name: "_b", scope: !314, file: !3, line: 120, type: !15)
!323 = !DILocation(line: 120, column: 31, scope: !314)
!324 = !DILocation(line: 120, column: 68, scope: !314)
!325 = !DILocation(line: 122, column: 9, scope: !314)
!326 = !DILocation(line: 122, column: 13, scope: !314)
!327 = !DILocation(line: 122, column: 21, scope: !314)
!328 = !DILocation(line: 122, column: 25, scope: !314)
!329 = !DILocation(line: 122, column: 19, scope: !314)
!330 = !DILocation(line: 122, column: 2, scope: !314)
!331 = distinct !DISubprogram(name: "btree_int_free", scope: !3, file: !3, line: 125, type: !45, scopeLine: 125, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !10, retainedNodes: !52)
!332 = !DILocalVariable(name: "node", arg: 1, scope: !331, file: !3, line: 125, type: !23)
!333 = !DILocation(line: 125, column: 47, scope: !331)
!334 = !DILocation(line: 126, column: 7, scope: !331)
!335 = !DILocation(line: 126, column: 2, scope: !331)
!336 = !DILocation(line: 127, column: 1, scope: !331)
