; ModuleID = 'kv_store/test.c'
source_filename = "kv_store/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.kv_store_ops = type { ptr, ptr, ptr, ptr }
%struct.kv_store = type { [1021 x ptr], ptr }
%struct.kv_store_node = type { ptr }
%struct.kv_store_int = type { %struct.kv_store }
%struct.kv_store_int_entry = type { i32, i32 }
%struct.kv_store_int_node = type { %struct.kv_store_node, i32, i32 }

@KV_STORE_INT_OPS = internal constant %struct.kv_store_ops { ptr @kv_store_int_alloc, ptr @kv_store_int_hash, ptr @kv_store_int_eq, ptr @kv_store_int_free }, align 8, !dbg !0
@.str = private unnamed_addr constant [20 x i8] c"Key: %d, Value: %d\0A\00", align 1, !dbg !25

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_init(ptr noundef %0, ptr noundef %1) #0 !dbg !64 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !77, metadata !DIExpression()), !dbg !78
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !79, metadata !DIExpression()), !dbg !80
  %5 = load ptr, ptr %3, align 8, !dbg !81
  %6 = getelementptr inbounds %struct.kv_store, ptr %5, i32 0, i32 0, !dbg !82
  call void @llvm.memset.p0.i64(ptr align 8 %6, i8 0, i64 8168, i1 false), !dbg !83
  %7 = load ptr, ptr %4, align 8, !dbg !84
  %8 = load ptr, ptr %3, align 8, !dbg !85
  %9 = getelementptr inbounds %struct.kv_store, ptr %8, i32 0, i32 1, !dbg !86
  store ptr %7, ptr %9, align 8, !dbg !87
  ret void, !dbg !88
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_insert(ptr noundef %0, ptr noundef %1) #0 !dbg !89 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !92, metadata !DIExpression()), !dbg !93
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !94, metadata !DIExpression()), !dbg !95
  call void @llvm.dbg.declare(metadata ptr %5, metadata !96, metadata !DIExpression()), !dbg !97
  %8 = load ptr, ptr %3, align 8, !dbg !98
  %9 = getelementptr inbounds %struct.kv_store, ptr %8, i32 0, i32 1, !dbg !99
  %10 = load ptr, ptr %9, align 8, !dbg !99
  %11 = getelementptr inbounds %struct.kv_store_ops, ptr %10, i32 0, i32 0, !dbg !100
  %12 = load ptr, ptr %11, align 8, !dbg !100
  %13 = load ptr, ptr %4, align 8, !dbg !101
  %14 = call ptr %12(ptr noundef %13), !dbg !98
  store ptr %14, ptr %5, align 8, !dbg !97
  call void @llvm.dbg.declare(metadata ptr %6, metadata !102, metadata !DIExpression()), !dbg !103
  %15 = load ptr, ptr %3, align 8, !dbg !104
  %16 = getelementptr inbounds %struct.kv_store, ptr %15, i32 0, i32 1, !dbg !105
  %17 = load ptr, ptr %16, align 8, !dbg !105
  %18 = getelementptr inbounds %struct.kv_store_ops, ptr %17, i32 0, i32 1, !dbg !106
  %19 = load ptr, ptr %18, align 8, !dbg !106
  %20 = load ptr, ptr %5, align 8, !dbg !107
  %21 = call i64 %19(ptr noundef %20), !dbg !104
  store i64 %21, ptr %6, align 8, !dbg !103
  call void @llvm.dbg.declare(metadata ptr %7, metadata !108, metadata !DIExpression()), !dbg !109
  %22 = load i64, ptr %6, align 8, !dbg !110
  %23 = urem i64 %22, 1021, !dbg !111
  store i64 %23, ptr %7, align 8, !dbg !109
  %24 = load ptr, ptr %3, align 8, !dbg !112
  %25 = getelementptr inbounds %struct.kv_store, ptr %24, i32 0, i32 0, !dbg !113
  %26 = load i64, ptr %7, align 8, !dbg !114
  %27 = getelementptr inbounds [1021 x ptr], ptr %25, i64 0, i64 %26, !dbg !112
  %28 = load ptr, ptr %27, align 8, !dbg !112
  %29 = load ptr, ptr %5, align 8, !dbg !115
  %30 = getelementptr inbounds %struct.kv_store_node, ptr %29, i32 0, i32 0, !dbg !116
  store ptr %28, ptr %30, align 8, !dbg !117
  %31 = load ptr, ptr %5, align 8, !dbg !118
  %32 = load ptr, ptr %3, align 8, !dbg !119
  %33 = getelementptr inbounds %struct.kv_store, ptr %32, i32 0, i32 0, !dbg !120
  %34 = load i64, ptr %7, align 8, !dbg !121
  %35 = getelementptr inbounds [1021 x ptr], ptr %33, i64 0, i64 %34, !dbg !119
  store ptr %31, ptr %35, align 8, !dbg !122
  ret void, !dbg !123
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @kv_store_get(ptr noundef %0, ptr noundef %1) #0 !dbg !124 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !127, metadata !DIExpression()), !dbg !128
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !129, metadata !DIExpression()), !dbg !130
  call void @llvm.dbg.declare(metadata ptr %6, metadata !131, metadata !DIExpression()), !dbg !132
  %10 = load ptr, ptr %4, align 8, !dbg !133
  %11 = getelementptr inbounds %struct.kv_store, ptr %10, i32 0, i32 1, !dbg !134
  %12 = load ptr, ptr %11, align 8, !dbg !134
  %13 = getelementptr inbounds %struct.kv_store_ops, ptr %12, i32 0, i32 0, !dbg !135
  %14 = load ptr, ptr %13, align 8, !dbg !135
  %15 = load ptr, ptr %5, align 8, !dbg !136
  %16 = call ptr %14(ptr noundef %15), !dbg !133
  store ptr %16, ptr %6, align 8, !dbg !132
  call void @llvm.dbg.declare(metadata ptr %7, metadata !137, metadata !DIExpression()), !dbg !138
  %17 = load ptr, ptr %4, align 8, !dbg !139
  %18 = getelementptr inbounds %struct.kv_store, ptr %17, i32 0, i32 1, !dbg !140
  %19 = load ptr, ptr %18, align 8, !dbg !140
  %20 = getelementptr inbounds %struct.kv_store_ops, ptr %19, i32 0, i32 1, !dbg !141
  %21 = load ptr, ptr %20, align 8, !dbg !141
  %22 = load ptr, ptr %6, align 8, !dbg !142
  %23 = call i64 %21(ptr noundef %22), !dbg !139
  store i64 %23, ptr %7, align 8, !dbg !138
  call void @llvm.dbg.declare(metadata ptr %8, metadata !143, metadata !DIExpression()), !dbg !144
  %24 = load i64, ptr %7, align 8, !dbg !145
  %25 = urem i64 %24, 1021, !dbg !146
  store i64 %25, ptr %8, align 8, !dbg !144
  call void @llvm.dbg.declare(metadata ptr %9, metadata !147, metadata !DIExpression()), !dbg !149
  %26 = load ptr, ptr %4, align 8, !dbg !150
  %27 = getelementptr inbounds %struct.kv_store, ptr %26, i32 0, i32 0, !dbg !151
  %28 = load i64, ptr %8, align 8, !dbg !152
  %29 = getelementptr inbounds [1021 x ptr], ptr %27, i64 0, i64 %28, !dbg !150
  %30 = load ptr, ptr %29, align 8, !dbg !150
  store ptr %30, ptr %9, align 8, !dbg !149
  br label %31, !dbg !153

31:                                               ; preds = %46, %2
  %32 = load ptr, ptr %9, align 8, !dbg !154
  %33 = icmp ne ptr %32, null, !dbg !156
  br i1 %33, label %34, label %50, !dbg !157

34:                                               ; preds = %31
  %35 = load ptr, ptr %4, align 8, !dbg !158
  %36 = getelementptr inbounds %struct.kv_store, ptr %35, i32 0, i32 1, !dbg !161
  %37 = load ptr, ptr %36, align 8, !dbg !161
  %38 = getelementptr inbounds %struct.kv_store_ops, ptr %37, i32 0, i32 2, !dbg !162
  %39 = load ptr, ptr %38, align 8, !dbg !162
  %40 = load ptr, ptr %9, align 8, !dbg !163
  %41 = load ptr, ptr %5, align 8, !dbg !164
  %42 = call zeroext i1 %39(ptr noundef %40, ptr noundef %41), !dbg !158
  br i1 %42, label %43, label %45, !dbg !165

43:                                               ; preds = %34
  %44 = load ptr, ptr %9, align 8, !dbg !166
  store ptr %44, ptr %3, align 8, !dbg !168
  br label %51, !dbg !168

45:                                               ; preds = %34
  br label %46, !dbg !169

46:                                               ; preds = %45
  %47 = load ptr, ptr %9, align 8, !dbg !170
  %48 = getelementptr inbounds %struct.kv_store_node, ptr %47, i32 0, i32 0, !dbg !171
  %49 = load ptr, ptr %48, align 8, !dbg !171
  store ptr %49, ptr %9, align 8, !dbg !172
  br label %31, !dbg !173, !llvm.loop !174

50:                                               ; preds = %31
  store ptr null, ptr %3, align 8, !dbg !177
  br label %51, !dbg !177

51:                                               ; preds = %50, %43
  %52 = load ptr, ptr %3, align 8, !dbg !178
  ret ptr %52, !dbg !178
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_iter(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 !dbg !179 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i64, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !185, metadata !DIExpression()), !dbg !186
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !187, metadata !DIExpression()), !dbg !188
  store ptr %2, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !189, metadata !DIExpression()), !dbg !190
  call void @llvm.dbg.declare(metadata ptr %7, metadata !191, metadata !DIExpression()), !dbg !193
  store i64 0, ptr %7, align 8, !dbg !193
  br label %10, !dbg !194

10:                                               ; preds = %32, %3
  %11 = load i64, ptr %7, align 8, !dbg !195
  %12 = icmp ult i64 %11, 1021, !dbg !197
  br i1 %12, label %13, label %35, !dbg !198

13:                                               ; preds = %10
  call void @llvm.dbg.declare(metadata ptr %8, metadata !199, metadata !DIExpression()), !dbg !201
  %14 = load ptr, ptr %4, align 8, !dbg !202
  %15 = getelementptr inbounds %struct.kv_store, ptr %14, i32 0, i32 0, !dbg !203
  %16 = load i64, ptr %7, align 8, !dbg !204
  %17 = getelementptr inbounds [1021 x ptr], ptr %15, i64 0, i64 %16, !dbg !202
  %18 = load ptr, ptr %17, align 8, !dbg !202
  store ptr %18, ptr %8, align 8, !dbg !201
  br label %19, !dbg !205

19:                                               ; preds = %22, %13
  %20 = load ptr, ptr %8, align 8, !dbg !206
  %21 = icmp ne ptr %20, null, !dbg !207
  br i1 %21, label %22, label %31, !dbg !205

22:                                               ; preds = %19
  call void @llvm.dbg.declare(metadata ptr %9, metadata !208, metadata !DIExpression()), !dbg !210
  %23 = load ptr, ptr %8, align 8, !dbg !211
  %24 = getelementptr inbounds %struct.kv_store_node, ptr %23, i32 0, i32 0, !dbg !212
  %25 = load ptr, ptr %24, align 8, !dbg !212
  store ptr %25, ptr %9, align 8, !dbg !210
  %26 = load ptr, ptr %5, align 8, !dbg !213
  %27 = load ptr, ptr %4, align 8, !dbg !214
  %28 = load ptr, ptr %8, align 8, !dbg !215
  %29 = load ptr, ptr %6, align 8, !dbg !216
  call void %26(ptr noundef %27, ptr noundef %28, ptr noundef %29), !dbg !213
  %30 = load ptr, ptr %9, align 8, !dbg !217
  store ptr %30, ptr %8, align 8, !dbg !218
  br label %19, !dbg !205, !llvm.loop !219

31:                                               ; preds = %19
  br label %32, !dbg !221

32:                                               ; preds = %31
  %33 = load i64, ptr %7, align 8, !dbg !222
  %34 = add i64 %33, 1, !dbg !222
  store i64 %34, ptr %7, align 8, !dbg !222
  br label %10, !dbg !223, !llvm.loop !224

35:                                               ; preds = %10
  ret void, !dbg !226
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_destroy(ptr noundef %0) #0 !dbg !227 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !230, metadata !DIExpression()), !dbg !231
  %3 = load ptr, ptr %2, align 8, !dbg !232
  call void @kv_store_iter(ptr noundef %3, ptr noundef @kv_store_destroy_helper, ptr noundef null), !dbg !233
  %4 = load ptr, ptr %2, align 8, !dbg !234
  %5 = getelementptr inbounds %struct.kv_store, ptr %4, i32 0, i32 0, !dbg !235
  call void @llvm.memset.p0.i64(ptr align 8 %5, i8 0, i64 8168, i1 false), !dbg !236
  ret void, !dbg !237
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @kv_store_destroy_helper(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 !dbg !238 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !239, metadata !DIExpression()), !dbg !240
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !241, metadata !DIExpression()), !dbg !242
  store ptr %2, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !243, metadata !DIExpression()), !dbg !244
  %7 = load ptr, ptr %6, align 8, !dbg !245
  %8 = load ptr, ptr %4, align 8, !dbg !246
  %9 = getelementptr inbounds %struct.kv_store, ptr %8, i32 0, i32 1, !dbg !247
  %10 = load ptr, ptr %9, align 8, !dbg !247
  %11 = getelementptr inbounds %struct.kv_store_ops, ptr %10, i32 0, i32 3, !dbg !248
  %12 = load ptr, ptr %11, align 8, !dbg !248
  %13 = load ptr, ptr %5, align 8, !dbg !249
  call void %12(ptr noundef %13), !dbg !246
  ret void, !dbg !250
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_int_init(ptr noundef %0) #0 !dbg !251 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !258, metadata !DIExpression()), !dbg !259
  %3 = load ptr, ptr %2, align 8, !dbg !260
  %4 = getelementptr inbounds %struct.kv_store_int, ptr %3, i32 0, i32 0, !dbg !261
  call void @kv_store_init(ptr noundef %4, ptr noundef @KV_STORE_INT_OPS), !dbg !262
  ret void, !dbg !263
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_int_insert(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 !dbg !264 {
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca %struct.kv_store_int_entry, align 4
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !267, metadata !DIExpression()), !dbg !268
  store i32 %1, ptr %5, align 4
  call void @llvm.dbg.declare(metadata ptr %5, metadata !269, metadata !DIExpression()), !dbg !270
  store i32 %2, ptr %6, align 4
  call void @llvm.dbg.declare(metadata ptr %6, metadata !271, metadata !DIExpression()), !dbg !272
  call void @llvm.dbg.declare(metadata ptr %7, metadata !273, metadata !DIExpression()), !dbg !274
  %8 = getelementptr inbounds %struct.kv_store_int_entry, ptr %7, i32 0, i32 0, !dbg !275
  %9 = load i32, ptr %5, align 4, !dbg !276
  store i32 %9, ptr %8, align 4, !dbg !275
  %10 = getelementptr inbounds %struct.kv_store_int_entry, ptr %7, i32 0, i32 1, !dbg !275
  %11 = load i32, ptr %6, align 4, !dbg !277
  store i32 %11, ptr %10, align 4, !dbg !275
  %12 = load ptr, ptr %4, align 8, !dbg !278
  %13 = getelementptr inbounds %struct.kv_store_int, ptr %12, i32 0, i32 0, !dbg !279
  call void @kv_store_insert(ptr noundef %13, ptr noundef %7), !dbg !280
  ret void, !dbg !281
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_int_dump(ptr noundef %0) #0 !dbg !282 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !283, metadata !DIExpression()), !dbg !284
  %3 = load ptr, ptr %2, align 8, !dbg !285
  %4 = getelementptr inbounds %struct.kv_store_int, ptr %3, i32 0, i32 0, !dbg !286
  call void @kv_store_iter(ptr noundef %4, ptr noundef @kv_store_int_iter_print, ptr noundef null), !dbg !287
  ret void, !dbg !288
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @kv_store_int_iter_print(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 !dbg !289 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !290, metadata !DIExpression()), !dbg !291
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !292, metadata !DIExpression()), !dbg !293
  store ptr %2, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !294, metadata !DIExpression()), !dbg !295
  %8 = load ptr, ptr %4, align 8, !dbg !296
  %9 = load ptr, ptr %6, align 8, !dbg !297
  call void @llvm.dbg.declare(metadata ptr %7, metadata !298, metadata !DIExpression()), !dbg !299
  %10 = load ptr, ptr %5, align 8, !dbg !300
  store ptr %10, ptr %7, align 8, !dbg !299
  %11 = load ptr, ptr %7, align 8, !dbg !301
  %12 = getelementptr inbounds %struct.kv_store_int_node, ptr %11, i32 0, i32 1, !dbg !302
  %13 = load i32, ptr %12, align 8, !dbg !302
  %14 = load ptr, ptr %7, align 8, !dbg !303
  %15 = getelementptr inbounds %struct.kv_store_int_node, ptr %14, i32 0, i32 2, !dbg !304
  %16 = load i32, ptr %15, align 4, !dbg !304
  %17 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %13, i32 noundef %16), !dbg !305
  ret void, !dbg !306
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local zeroext i1 @kv_store_int_get(ptr noundef %0, i32 noundef %1, ptr noundef %2) #0 !dbg !307 {
  %4 = alloca i1, align 1
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca %struct.kv_store_int_entry, align 4
  %9 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !311, metadata !DIExpression()), !dbg !312
  store i32 %1, ptr %6, align 4
  call void @llvm.dbg.declare(metadata ptr %6, metadata !313, metadata !DIExpression()), !dbg !314
  store ptr %2, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !315, metadata !DIExpression()), !dbg !316
  call void @llvm.dbg.declare(metadata ptr %8, metadata !317, metadata !DIExpression()), !dbg !318
  %10 = getelementptr inbounds %struct.kv_store_int_entry, ptr %8, i32 0, i32 0, !dbg !319
  %11 = load i32, ptr %6, align 4, !dbg !320
  store i32 %11, ptr %10, align 4, !dbg !319
  %12 = getelementptr inbounds %struct.kv_store_int_entry, ptr %8, i32 0, i32 1, !dbg !319
  store i32 0, ptr %12, align 4, !dbg !319
  call void @llvm.dbg.declare(metadata ptr %9, metadata !321, metadata !DIExpression()), !dbg !322
  %13 = load ptr, ptr %5, align 8, !dbg !323
  %14 = getelementptr inbounds %struct.kv_store_int, ptr %13, i32 0, i32 0, !dbg !324
  %15 = call ptr @kv_store_get(ptr noundef %14, ptr noundef %8), !dbg !325
  store ptr %15, ptr %9, align 8, !dbg !322
  %16 = load ptr, ptr %9, align 8, !dbg !326
  %17 = icmp eq ptr %16, null, !dbg !328
  br i1 %17, label %18, label %19, !dbg !329

18:                                               ; preds = %3
  store i1 false, ptr %4, align 1, !dbg !330
  br label %24, !dbg !330

19:                                               ; preds = %3
  %20 = load ptr, ptr %9, align 8, !dbg !332
  %21 = getelementptr inbounds %struct.kv_store_int_node, ptr %20, i32 0, i32 2, !dbg !333
  %22 = load i32, ptr %21, align 4, !dbg !333
  %23 = load ptr, ptr %7, align 8, !dbg !334
  store i32 %22, ptr %23, align 4, !dbg !335
  store i1 true, ptr %4, align 1, !dbg !336
  br label %24, !dbg !336

24:                                               ; preds = %19, %18
  %25 = load i1, ptr %4, align 1, !dbg !337
  ret i1 %25, !dbg !337
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kv_store_int_destory(ptr noundef %0) #0 !dbg !338 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !339, metadata !DIExpression()), !dbg !340
  %3 = load ptr, ptr %2, align 8, !dbg !341
  %4 = getelementptr inbounds %struct.kv_store_int, ptr %3, i32 0, i32 0, !dbg !342
  call void @kv_store_destroy(ptr noundef %4), !dbg !343
  ret void, !dbg !344
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !345 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca %struct.kv_store_int, align 8
  %7 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !350, metadata !DIExpression()), !dbg !351
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !352, metadata !DIExpression()), !dbg !353
  %8 = load i32, ptr %4, align 4, !dbg !354
  %9 = load ptr, ptr %5, align 8, !dbg !355
  call void @llvm.dbg.declare(metadata ptr %6, metadata !356, metadata !DIExpression()), !dbg !357
  call void @kv_store_int_init(ptr noundef %6), !dbg !358
  call void @llvm.dbg.declare(metadata ptr %7, metadata !359, metadata !DIExpression()), !dbg !361
  store i64 0, ptr %7, align 8, !dbg !361
  br label %10, !dbg !362

10:                                               ; preds = %19, %2
  %11 = load i64, ptr %7, align 8, !dbg !363
  %12 = icmp ult i64 %11, 1024, !dbg !365
  br i1 %12, label %13, label %22, !dbg !366

13:                                               ; preds = %10
  %14 = load i64, ptr %7, align 8, !dbg !367
  %15 = trunc i64 %14 to i32, !dbg !367
  %16 = load i64, ptr %7, align 8, !dbg !369
  %17 = add i64 %16, 1, !dbg !370
  %18 = trunc i64 %17 to i32, !dbg !369
  call void @kv_store_int_insert(ptr noundef %6, i32 noundef %15, i32 noundef %18), !dbg !371
  br label %19, !dbg !372

19:                                               ; preds = %13
  %20 = load i64, ptr %7, align 8, !dbg !373
  %21 = add i64 %20, 1, !dbg !373
  store i64 %21, ptr %7, align 8, !dbg !373
  br label %10, !dbg !374, !llvm.loop !375

22:                                               ; preds = %10
  call void @kv_store_int_dump(ptr noundef %6), !dbg !377
  call void @kv_store_int_destory(ptr noundef %6), !dbg !378
  ret i32 0, !dbg !379
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @kv_store_int_alloc(ptr noundef %0) #0 !dbg !380 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !381, metadata !DIExpression()), !dbg !382
  call void @llvm.dbg.declare(metadata ptr %3, metadata !383, metadata !DIExpression()), !dbg !385
  %5 = call noalias ptr @malloc(i64 noundef 16) #7, !dbg !386
  store ptr %5, ptr %3, align 8, !dbg !385
  %6 = load ptr, ptr %3, align 8, !dbg !387
  %7 = icmp eq ptr %6, null, !dbg !389
  br i1 %7, label %8, label %9, !dbg !390

8:                                                ; preds = %1
  call void @abort() #8, !dbg !391
  unreachable, !dbg !391

9:                                                ; preds = %1
  call void @llvm.dbg.declare(metadata ptr %4, metadata !393, metadata !DIExpression()), !dbg !394
  %10 = load ptr, ptr %2, align 8, !dbg !395
  store ptr %10, ptr %4, align 8, !dbg !394
  %11 = load ptr, ptr %4, align 8, !dbg !396
  %12 = getelementptr inbounds %struct.kv_store_int_entry, ptr %11, i32 0, i32 0, !dbg !397
  %13 = load i32, ptr %12, align 4, !dbg !397
  %14 = load ptr, ptr %3, align 8, !dbg !398
  %15 = getelementptr inbounds %struct.kv_store_int_node, ptr %14, i32 0, i32 1, !dbg !399
  store i32 %13, ptr %15, align 8, !dbg !400
  %16 = load ptr, ptr %4, align 8, !dbg !401
  %17 = getelementptr inbounds %struct.kv_store_int_entry, ptr %16, i32 0, i32 1, !dbg !402
  %18 = load i32, ptr %17, align 4, !dbg !402
  %19 = load ptr, ptr %3, align 8, !dbg !403
  %20 = getelementptr inbounds %struct.kv_store_int_node, ptr %19, i32 0, i32 2, !dbg !404
  store i32 %18, ptr %20, align 4, !dbg !405
  %21 = load ptr, ptr %3, align 8, !dbg !406
  %22 = getelementptr inbounds %struct.kv_store_int_node, ptr %21, i32 0, i32 0, !dbg !407
  ret ptr %22, !dbg !408
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i64 @kv_store_int_hash(ptr noundef %0) #0 !dbg !409 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !410, metadata !DIExpression()), !dbg !411
  call void @llvm.dbg.declare(metadata ptr %3, metadata !412, metadata !DIExpression()), !dbg !413
  %4 = load ptr, ptr %2, align 8, !dbg !414
  store ptr %4, ptr %3, align 8, !dbg !413
  %5 = load ptr, ptr %3, align 8, !dbg !415
  %6 = getelementptr inbounds %struct.kv_store_int_node, ptr %5, i32 0, i32 1, !dbg !416
  %7 = load i32, ptr %6, align 8, !dbg !416
  %8 = sext i32 %7 to i64, !dbg !415
  ret i64 %8, !dbg !417
}

; Function Attrs: noinline nounwind optnone uwtable
define internal zeroext i1 @kv_store_int_eq(ptr noundef %0, ptr noundef %1) #0 !dbg !418 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !419, metadata !DIExpression()), !dbg !420
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !421, metadata !DIExpression()), !dbg !422
  call void @llvm.dbg.declare(metadata ptr %5, metadata !423, metadata !DIExpression()), !dbg !424
  %7 = load ptr, ptr %3, align 8, !dbg !425
  store ptr %7, ptr %5, align 8, !dbg !424
  call void @llvm.dbg.declare(metadata ptr %6, metadata !426, metadata !DIExpression()), !dbg !427
  %8 = load ptr, ptr %4, align 8, !dbg !428
  store ptr %8, ptr %6, align 8, !dbg !427
  %9 = load ptr, ptr %5, align 8, !dbg !429
  %10 = getelementptr inbounds %struct.kv_store_int_node, ptr %9, i32 0, i32 1, !dbg !430
  %11 = load i32, ptr %10, align 8, !dbg !430
  %12 = load ptr, ptr %6, align 8, !dbg !431
  %13 = getelementptr inbounds %struct.kv_store_int_entry, ptr %12, i32 0, i32 0, !dbg !432
  %14 = load i32, ptr %13, align 4, !dbg !432
  %15 = icmp eq i32 %11, %14, !dbg !433
  ret i1 %15, !dbg !434
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @kv_store_int_free(ptr noundef %0) #0 !dbg !435 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !436, metadata !DIExpression()), !dbg !437
  %3 = load ptr, ptr %2, align 8, !dbg !438
  call void @free(ptr noundef %3) #9, !dbg !439
  ret void, !dbg !440
}

; Function Attrs: nounwind allocsize(0)
declare noalias ptr @malloc(i64 noundef) #3

; Function Attrs: cold noreturn nounwind
declare void @abort() #4

; Function Attrs: nounwind
declare void @free(ptr noundef) #5

declare i32 @printf(ptr noundef, ...) #6

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #3 = { nounwind allocsize(0) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { cold noreturn nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #7 = { nounwind allocsize(0) }
attributes #8 = { cold noreturn nounwind }
attributes #9 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!56, !57, !58, !59, !60, !61, !62}
!llvm.ident = !{!63}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "KV_STORE_INT_OPS", scope: !2, file: !3, line: 147, type: !31, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !24, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "kv_store/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "1c33084f277ddb70bdb120988e75b4a8")
!4 = !{!5, !6, !18}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!6 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !7, size: 64)
!7 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !8)
!8 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "kv_store_int_node", file: !3, line: 101, size: 128, elements: !9)
!9 = !{!10, !15, !17}
!10 = !DIDerivedType(tag: DW_TAG_member, name: "node", scope: !8, file: !3, line: 102, baseType: !11, size: 64)
!11 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "kv_store_node", file: !3, line: 36, size: 64, elements: !12)
!12 = !{!13}
!13 = !DIDerivedType(tag: DW_TAG_member, name: "next", scope: !11, file: !3, line: 37, baseType: !14, size: 64)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !11, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_member, name: "key", scope: !8, file: !3, line: 103, baseType: !16, size: 32, offset: 64)
!16 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!17 = !DIDerivedType(tag: DW_TAG_member, name: "value", scope: !8, file: !3, line: 104, baseType: !16, size: 32, offset: 96)
!18 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !19, size: 64)
!19 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !20)
!20 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "kv_store_int_entry", file: !3, line: 95, size: 64, elements: !21)
!21 = !{!22, !23}
!22 = !DIDerivedType(tag: DW_TAG_member, name: "key", scope: !20, file: !3, line: 96, baseType: !16, size: 32)
!23 = !DIDerivedType(tag: DW_TAG_member, name: "value", scope: !20, file: !3, line: 97, baseType: !16, size: 32, offset: 32)
!24 = !{!0, !25}
!25 = !DIGlobalVariableExpression(var: !26, expr: !DIExpression())
!26 = distinct !DIGlobalVariable(scope: null, file: !3, line: 128, type: !27, isLocal: true, isDefinition: true)
!27 = !DICompositeType(tag: DW_TAG_array_type, baseType: !28, size: 160, elements: !29)
!28 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!29 = !{!30}
!30 = !DISubrange(count: 20)
!31 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !32)
!32 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "kv_store_ops", file: !3, line: 24, size: 256, elements: !33)
!33 = !{!34, !38, !47, !52}
!34 = !DIDerivedType(tag: DW_TAG_member, name: "alloc", scope: !32, file: !3, line: 25, baseType: !35, size: 64)
!35 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !36, size: 64)
!36 = !DISubroutineType(types: !37)
!37 = !{!14, !5}
!38 = !DIDerivedType(tag: DW_TAG_member, name: "hash", scope: !32, file: !3, line: 26, baseType: !39, size: 64, offset: 64)
!39 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !40, size: 64)
!40 = !DISubroutineType(types: !41)
!41 = !{!42, !45}
!42 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !43, line: 18, baseType: !44)
!43 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!44 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!45 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !46, size: 64)
!46 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !11)
!47 = !DIDerivedType(tag: DW_TAG_member, name: "eq", scope: !32, file: !3, line: 27, baseType: !48, size: 64, offset: 128)
!48 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !49, size: 64)
!49 = !DISubroutineType(types: !50)
!50 = !{!51, !45, !5}
!51 = !DIBasicType(name: "_Bool", size: 8, encoding: DW_ATE_boolean)
!52 = !DIDerivedType(tag: DW_TAG_member, name: "free", scope: !32, file: !3, line: 28, baseType: !53, size: 64, offset: 192)
!53 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !54, size: 64)
!54 = !DISubroutineType(types: !55)
!55 = !{null, !14}
!56 = !{i32 7, !"Dwarf Version", i32 5}
!57 = !{i32 2, !"Debug Info Version", i32 3}
!58 = !{i32 1, !"wchar_size", i32 4}
!59 = !{i32 8, !"PIC Level", i32 2}
!60 = !{i32 7, !"PIE Level", i32 2}
!61 = !{i32 7, !"uwtable", i32 2}
!62 = !{i32 7, !"frame-pointer", i32 2}
!63 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!64 = distinct !DISubprogram(name: "kv_store_init", scope: !3, file: !3, line: 40, type: !65, scopeLine: 40, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!65 = !DISubroutineType(types: !66)
!66 = !{null, !67, !75}
!67 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !68, size: 64)
!68 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "kv_store", file: !3, line: 31, size: 65408, elements: !69)
!69 = !{!70, !74}
!70 = !DIDerivedType(tag: DW_TAG_member, name: "base", scope: !68, file: !3, line: 32, baseType: !71, size: 65344)
!71 = !DICompositeType(tag: DW_TAG_array_type, baseType: !14, size: 65344, elements: !72)
!72 = !{!73}
!73 = !DISubrange(count: 1021)
!74 = !DIDerivedType(tag: DW_TAG_member, name: "ops", scope: !68, file: !3, line: 33, baseType: !75, size: 64, offset: 65344)
!75 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !31, size: 64)
!76 = !{}
!77 = !DILocalVariable(name: "store", arg: 1, scope: !64, file: !3, line: 40, type: !67)
!78 = !DILocation(line: 40, column: 37, scope: !64)
!79 = !DILocalVariable(name: "ops", arg: 2, scope: !64, file: !3, line: 40, type: !75)
!80 = !DILocation(line: 40, column: 71, scope: !64)
!81 = !DILocation(line: 41, column: 10, scope: !64)
!82 = !DILocation(line: 41, column: 17, scope: !64)
!83 = !DILocation(line: 41, column: 2, scope: !64)
!84 = !DILocation(line: 42, column: 15, scope: !64)
!85 = !DILocation(line: 42, column: 2, scope: !64)
!86 = !DILocation(line: 42, column: 9, scope: !64)
!87 = !DILocation(line: 42, column: 13, scope: !64)
!88 = !DILocation(line: 43, column: 1, scope: !64)
!89 = distinct !DISubprogram(name: "kv_store_insert", scope: !3, file: !3, line: 45, type: !90, scopeLine: 45, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!90 = !DISubroutineType(types: !91)
!91 = !{null, !67, !5}
!92 = !DILocalVariable(name: "store", arg: 1, scope: !89, file: !3, line: 45, type: !67)
!93 = !DILocation(line: 45, column: 39, scope: !89)
!94 = !DILocalVariable(name: "value", arg: 2, scope: !89, file: !3, line: 45, type: !5)
!95 = !DILocation(line: 45, column: 52, scope: !89)
!96 = !DILocalVariable(name: "node", scope: !89, file: !3, line: 46, type: !14)
!97 = !DILocation(line: 46, column: 24, scope: !89)
!98 = !DILocation(line: 46, column: 31, scope: !89)
!99 = !DILocation(line: 46, column: 38, scope: !89)
!100 = !DILocation(line: 46, column: 43, scope: !89)
!101 = !DILocation(line: 46, column: 49, scope: !89)
!102 = !DILocalVariable(name: "hash", scope: !89, file: !3, line: 47, type: !42)
!103 = !DILocation(line: 47, column: 9, scope: !89)
!104 = !DILocation(line: 47, column: 16, scope: !89)
!105 = !DILocation(line: 47, column: 23, scope: !89)
!106 = !DILocation(line: 47, column: 28, scope: !89)
!107 = !DILocation(line: 47, column: 33, scope: !89)
!108 = !DILocalVariable(name: "bucket", scope: !89, file: !3, line: 50, type: !42)
!109 = !DILocation(line: 50, column: 9, scope: !89)
!110 = !DILocation(line: 50, column: 18, scope: !89)
!111 = !DILocation(line: 50, column: 23, scope: !89)
!112 = !DILocation(line: 51, column: 15, scope: !89)
!113 = !DILocation(line: 51, column: 22, scope: !89)
!114 = !DILocation(line: 51, column: 27, scope: !89)
!115 = !DILocation(line: 51, column: 2, scope: !89)
!116 = !DILocation(line: 51, column: 8, scope: !89)
!117 = !DILocation(line: 51, column: 13, scope: !89)
!118 = !DILocation(line: 52, column: 24, scope: !89)
!119 = !DILocation(line: 52, column: 2, scope: !89)
!120 = !DILocation(line: 52, column: 9, scope: !89)
!121 = !DILocation(line: 52, column: 14, scope: !89)
!122 = !DILocation(line: 52, column: 22, scope: !89)
!123 = !DILocation(line: 53, column: 1, scope: !89)
!124 = distinct !DISubprogram(name: "kv_store_get", scope: !3, file: !3, line: 55, type: !125, scopeLine: 55, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!125 = !DISubroutineType(types: !126)
!126 = !{!45, !67, !5}
!127 = !DILocalVariable(name: "store", arg: 1, scope: !124, file: !3, line: 55, type: !67)
!128 = !DILocation(line: 55, column: 59, scope: !124)
!129 = !DILocalVariable(name: "value", arg: 2, scope: !124, file: !3, line: 55, type: !5)
!130 = !DILocation(line: 55, column: 72, scope: !124)
!131 = !DILocalVariable(name: "node", scope: !124, file: !3, line: 56, type: !14)
!132 = !DILocation(line: 56, column: 24, scope: !124)
!133 = !DILocation(line: 56, column: 31, scope: !124)
!134 = !DILocation(line: 56, column: 38, scope: !124)
!135 = !DILocation(line: 56, column: 43, scope: !124)
!136 = !DILocation(line: 56, column: 49, scope: !124)
!137 = !DILocalVariable(name: "hash", scope: !124, file: !3, line: 57, type: !42)
!138 = !DILocation(line: 57, column: 9, scope: !124)
!139 = !DILocation(line: 57, column: 16, scope: !124)
!140 = !DILocation(line: 57, column: 23, scope: !124)
!141 = !DILocation(line: 57, column: 28, scope: !124)
!142 = !DILocation(line: 57, column: 33, scope: !124)
!143 = !DILocalVariable(name: "bucket", scope: !124, file: !3, line: 60, type: !42)
!144 = !DILocation(line: 60, column: 9, scope: !124)
!145 = !DILocation(line: 60, column: 18, scope: !124)
!146 = !DILocation(line: 60, column: 23, scope: !124)
!147 = !DILocalVariable(name: "curr", scope: !148, file: !3, line: 61, type: !45)
!148 = distinct !DILexicalBlock(scope: !124, file: !3, line: 61, column: 2)
!149 = !DILocation(line: 61, column: 35, scope: !148)
!150 = !DILocation(line: 61, column: 42, scope: !148)
!151 = !DILocation(line: 61, column: 49, scope: !148)
!152 = !DILocation(line: 61, column: 54, scope: !148)
!153 = !DILocation(line: 61, column: 7, scope: !148)
!154 = !DILocation(line: 61, column: 63, scope: !155)
!155 = distinct !DILexicalBlock(scope: !148, file: !3, line: 61, column: 2)
!156 = !DILocation(line: 61, column: 68, scope: !155)
!157 = !DILocation(line: 61, column: 2, scope: !148)
!158 = !DILocation(line: 62, column: 7, scope: !159)
!159 = distinct !DILexicalBlock(scope: !160, file: !3, line: 62, column: 7)
!160 = distinct !DILexicalBlock(scope: !155, file: !3, line: 61, column: 96)
!161 = !DILocation(line: 62, column: 14, scope: !159)
!162 = !DILocation(line: 62, column: 19, scope: !159)
!163 = !DILocation(line: 62, column: 22, scope: !159)
!164 = !DILocation(line: 62, column: 28, scope: !159)
!165 = !DILocation(line: 62, column: 7, scope: !160)
!166 = !DILocation(line: 63, column: 11, scope: !167)
!167 = distinct !DILexicalBlock(scope: !159, file: !3, line: 62, column: 36)
!168 = !DILocation(line: 63, column: 4, scope: !167)
!169 = !DILocation(line: 65, column: 2, scope: !160)
!170 = !DILocation(line: 61, column: 84, scope: !155)
!171 = !DILocation(line: 61, column: 90, scope: !155)
!172 = !DILocation(line: 61, column: 82, scope: !155)
!173 = !DILocation(line: 61, column: 2, scope: !155)
!174 = distinct !{!174, !157, !175, !176}
!175 = !DILocation(line: 65, column: 2, scope: !148)
!176 = !{!"llvm.loop.mustprogress"}
!177 = !DILocation(line: 66, column: 2, scope: !124)
!178 = !DILocation(line: 67, column: 1, scope: !124)
!179 = distinct !DISubprogram(name: "kv_store_iter", scope: !3, file: !3, line: 69, type: !180, scopeLine: 69, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!180 = !DISubroutineType(types: !181)
!181 = !{null, !67, !182, !5}
!182 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !183, size: 64)
!183 = !DISubroutineType(types: !184)
!184 = !{null, !67, !14, !5}
!185 = !DILocalVariable(name: "store", arg: 1, scope: !179, file: !3, line: 69, type: !67)
!186 = !DILocation(line: 69, column: 37, scope: !179)
!187 = !DILocalVariable(name: "iter", arg: 2, scope: !179, file: !3, line: 69, type: !182)
!188 = !DILocation(line: 69, column: 51, scope: !179)
!189 = !DILocalVariable(name: "arg", arg: 3, scope: !179, file: !3, line: 69, type: !5)
!190 = !DILocation(line: 69, column: 115, scope: !179)
!191 = !DILocalVariable(name: "bucket", scope: !192, file: !3, line: 70, type: !42)
!192 = distinct !DILexicalBlock(scope: !179, file: !3, line: 70, column: 2)
!193 = !DILocation(line: 70, column: 14, scope: !192)
!194 = !DILocation(line: 70, column: 7, scope: !192)
!195 = !DILocation(line: 70, column: 26, scope: !196)
!196 = distinct !DILexicalBlock(scope: !192, file: !3, line: 70, column: 2)
!197 = !DILocation(line: 70, column: 33, scope: !196)
!198 = !DILocation(line: 70, column: 2, scope: !192)
!199 = !DILocalVariable(name: "curr", scope: !200, file: !3, line: 71, type: !14)
!200 = distinct !DILexicalBlock(scope: !196, file: !3, line: 70, column: 57)
!201 = !DILocation(line: 71, column: 25, scope: !200)
!202 = !DILocation(line: 71, column: 32, scope: !200)
!203 = !DILocation(line: 71, column: 39, scope: !200)
!204 = !DILocation(line: 71, column: 44, scope: !200)
!205 = !DILocation(line: 72, column: 3, scope: !200)
!206 = !DILocation(line: 72, column: 10, scope: !200)
!207 = !DILocation(line: 72, column: 15, scope: !200)
!208 = !DILocalVariable(name: "next", scope: !209, file: !3, line: 73, type: !14)
!209 = distinct !DILexicalBlock(scope: !200, file: !3, line: 72, column: 24)
!210 = !DILocation(line: 73, column: 26, scope: !209)
!211 = !DILocation(line: 73, column: 33, scope: !209)
!212 = !DILocation(line: 73, column: 39, scope: !209)
!213 = !DILocation(line: 74, column: 4, scope: !209)
!214 = !DILocation(line: 74, column: 9, scope: !209)
!215 = !DILocation(line: 74, column: 16, scope: !209)
!216 = !DILocation(line: 74, column: 22, scope: !209)
!217 = !DILocation(line: 75, column: 11, scope: !209)
!218 = !DILocation(line: 75, column: 9, scope: !209)
!219 = distinct !{!219, !205, !220, !176}
!220 = !DILocation(line: 76, column: 3, scope: !200)
!221 = !DILocation(line: 77, column: 2, scope: !200)
!222 = !DILocation(line: 70, column: 53, scope: !196)
!223 = !DILocation(line: 70, column: 2, scope: !196)
!224 = distinct !{!224, !198, !225, !176}
!225 = !DILocation(line: 77, column: 2, scope: !192)
!226 = !DILocation(line: 78, column: 1, scope: !179)
!227 = distinct !DISubprogram(name: "kv_store_destroy", scope: !3, file: !3, line: 85, type: !228, scopeLine: 85, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!228 = !DISubroutineType(types: !229)
!229 = !{null, !67}
!230 = !DILocalVariable(name: "store", arg: 1, scope: !227, file: !3, line: 85, type: !67)
!231 = !DILocation(line: 85, column: 40, scope: !227)
!232 = !DILocation(line: 86, column: 16, scope: !227)
!233 = !DILocation(line: 86, column: 2, scope: !227)
!234 = !DILocation(line: 88, column: 10, scope: !227)
!235 = !DILocation(line: 88, column: 17, scope: !227)
!236 = !DILocation(line: 88, column: 2, scope: !227)
!237 = !DILocation(line: 89, column: 1, scope: !227)
!238 = distinct !DISubprogram(name: "kv_store_destroy_helper", scope: !3, file: !3, line: 80, type: !183, scopeLine: 80, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !76)
!239 = !DILocalVariable(name: "store", arg: 1, scope: !238, file: !3, line: 80, type: !67)
!240 = !DILocation(line: 80, column: 54, scope: !238)
!241 = !DILocalVariable(name: "node", arg: 2, scope: !238, file: !3, line: 80, type: !14)
!242 = !DILocation(line: 80, column: 83, scope: !238)
!243 = !DILocalVariable(name: "arg", arg: 3, scope: !238, file: !3, line: 80, type: !5)
!244 = !DILocation(line: 80, column: 95, scope: !238)
!245 = !DILocation(line: 81, column: 9, scope: !238)
!246 = !DILocation(line: 82, column: 2, scope: !238)
!247 = !DILocation(line: 82, column: 9, scope: !238)
!248 = !DILocation(line: 82, column: 14, scope: !238)
!249 = !DILocation(line: 82, column: 19, scope: !238)
!250 = !DILocation(line: 83, column: 1, scope: !238)
!251 = distinct !DISubprogram(name: "kv_store_int_init", scope: !3, file: !3, line: 154, type: !252, scopeLine: 154, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!252 = !DISubroutineType(types: !253)
!253 = !{null, !254}
!254 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !255, size: 64)
!255 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "kv_store_int", file: !3, line: 91, size: 65408, elements: !256)
!256 = !{!257}
!257 = !DIDerivedType(tag: DW_TAG_member, name: "store", scope: !255, file: !3, line: 92, baseType: !68, size: 65408)
!258 = !DILocalVariable(name: "store", arg: 1, scope: !251, file: !3, line: 154, type: !254)
!259 = !DILocation(line: 154, column: 45, scope: !251)
!260 = !DILocation(line: 155, column: 17, scope: !251)
!261 = !DILocation(line: 155, column: 24, scope: !251)
!262 = !DILocation(line: 155, column: 2, scope: !251)
!263 = !DILocation(line: 156, column: 1, scope: !251)
!264 = distinct !DISubprogram(name: "kv_store_int_insert", scope: !3, file: !3, line: 158, type: !265, scopeLine: 158, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!265 = !DISubroutineType(types: !266)
!266 = !{null, !254, !16, !16}
!267 = !DILocalVariable(name: "store", arg: 1, scope: !264, file: !3, line: 158, type: !254)
!268 = !DILocation(line: 158, column: 47, scope: !264)
!269 = !DILocalVariable(name: "key", arg: 2, scope: !264, file: !3, line: 158, type: !16)
!270 = !DILocation(line: 158, column: 58, scope: !264)
!271 = !DILocalVariable(name: "value", arg: 3, scope: !264, file: !3, line: 158, type: !16)
!272 = !DILocation(line: 158, column: 67, scope: !264)
!273 = !DILocalVariable(name: "entry", scope: !264, file: !3, line: 159, type: !20)
!274 = !DILocation(line: 159, column: 28, scope: !264)
!275 = !DILocation(line: 159, column: 36, scope: !264)
!276 = !DILocation(line: 161, column: 10, scope: !264)
!277 = !DILocation(line: 160, column: 12, scope: !264)
!278 = !DILocation(line: 163, column: 19, scope: !264)
!279 = !DILocation(line: 163, column: 26, scope: !264)
!280 = !DILocation(line: 163, column: 2, scope: !264)
!281 = !DILocation(line: 164, column: 1, scope: !264)
!282 = distinct !DISubprogram(name: "kv_store_int_dump", scope: !3, file: !3, line: 166, type: !252, scopeLine: 166, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!283 = !DILocalVariable(name: "store", arg: 1, scope: !282, file: !3, line: 166, type: !254)
!284 = !DILocation(line: 166, column: 45, scope: !282)
!285 = !DILocation(line: 167, column: 17, scope: !282)
!286 = !DILocation(line: 167, column: 24, scope: !282)
!287 = !DILocation(line: 167, column: 2, scope: !282)
!288 = !DILocation(line: 168, column: 1, scope: !282)
!289 = distinct !DISubprogram(name: "kv_store_int_iter_print", scope: !3, file: !3, line: 122, type: !183, scopeLine: 122, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !76)
!290 = !DILocalVariable(name: "store", arg: 1, scope: !289, file: !3, line: 122, type: !67)
!291 = !DILocation(line: 122, column: 54, scope: !289)
!292 = !DILocalVariable(name: "node", arg: 2, scope: !289, file: !3, line: 122, type: !14)
!293 = !DILocation(line: 122, column: 83, scope: !289)
!294 = !DILocalVariable(name: "arg", arg: 3, scope: !289, file: !3, line: 122, type: !5)
!295 = !DILocation(line: 122, column: 95, scope: !289)
!296 = !DILocation(line: 123, column: 9, scope: !289)
!297 = !DILocation(line: 124, column: 9, scope: !289)
!298 = !DILocalVariable(name: "node_int", scope: !289, file: !3, line: 126, type: !6)
!299 = !DILocation(line: 126, column: 34, scope: !289)
!300 = !DILocation(line: 126, column: 80, scope: !289)
!301 = !DILocation(line: 128, column: 33, scope: !289)
!302 = !DILocation(line: 128, column: 43, scope: !289)
!303 = !DILocation(line: 128, column: 48, scope: !289)
!304 = !DILocation(line: 128, column: 58, scope: !289)
!305 = !DILocation(line: 128, column: 2, scope: !289)
!306 = !DILocation(line: 129, column: 1, scope: !289)
!307 = distinct !DISubprogram(name: "kv_store_int_get", scope: !3, file: !3, line: 170, type: !308, scopeLine: 170, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!308 = !DISubroutineType(types: !309)
!309 = !{!51, !254, !16, !310}
!310 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!311 = !DILocalVariable(name: "store", arg: 1, scope: !307, file: !3, line: 170, type: !254)
!312 = !DILocation(line: 170, column: 44, scope: !307)
!313 = !DILocalVariable(name: "key", arg: 2, scope: !307, file: !3, line: 170, type: !16)
!314 = !DILocation(line: 170, column: 55, scope: !307)
!315 = !DILocalVariable(name: "value", arg: 3, scope: !307, file: !3, line: 170, type: !310)
!316 = !DILocation(line: 170, column: 65, scope: !307)
!317 = !DILocalVariable(name: "entry", scope: !307, file: !3, line: 171, type: !20)
!318 = !DILocation(line: 171, column: 28, scope: !307)
!319 = !DILocation(line: 171, column: 36, scope: !307)
!320 = !DILocation(line: 172, column: 10, scope: !307)
!321 = !DILocalVariable(name: "node", scope: !307, file: !3, line: 175, type: !6)
!322 = !DILocation(line: 175, column: 34, scope: !307)
!323 = !DILocation(line: 175, column: 90, scope: !307)
!324 = !DILocation(line: 175, column: 97, scope: !307)
!325 = !DILocation(line: 175, column: 76, scope: !307)
!326 = !DILocation(line: 176, column: 6, scope: !327)
!327 = distinct !DILexicalBlock(scope: !307, file: !3, line: 176, column: 6)
!328 = !DILocation(line: 176, column: 11, scope: !327)
!329 = !DILocation(line: 176, column: 6, scope: !307)
!330 = !DILocation(line: 177, column: 3, scope: !331)
!331 = distinct !DILexicalBlock(scope: !327, file: !3, line: 176, column: 20)
!332 = !DILocation(line: 180, column: 11, scope: !307)
!333 = !DILocation(line: 180, column: 17, scope: !307)
!334 = !DILocation(line: 180, column: 3, scope: !307)
!335 = !DILocation(line: 180, column: 9, scope: !307)
!336 = !DILocation(line: 181, column: 2, scope: !307)
!337 = !DILocation(line: 182, column: 1, scope: !307)
!338 = distinct !DISubprogram(name: "kv_store_int_destory", scope: !3, file: !3, line: 184, type: !252, scopeLine: 184, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!339 = !DILocalVariable(name: "store", arg: 1, scope: !338, file: !3, line: 184, type: !254)
!340 = !DILocation(line: 184, column: 48, scope: !338)
!341 = !DILocation(line: 185, column: 20, scope: !338)
!342 = !DILocation(line: 185, column: 27, scope: !338)
!343 = !DILocation(line: 185, column: 2, scope: !338)
!344 = !DILocation(line: 186, column: 1, scope: !338)
!345 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 241, type: !346, scopeLine: 242, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !76)
!346 = !DISubroutineType(types: !347)
!347 = !{!16, !16, !348}
!348 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !349, size: 64)
!349 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !28, size: 64)
!350 = !DILocalVariable(name: "argc", arg: 1, scope: !345, file: !3, line: 241, type: !16)
!351 = !DILocation(line: 241, column: 15, scope: !345)
!352 = !DILocalVariable(name: "argv", arg: 2, scope: !345, file: !3, line: 241, type: !348)
!353 = !DILocation(line: 241, column: 27, scope: !345)
!354 = !DILocation(line: 243, column: 9, scope: !345)
!355 = !DILocation(line: 244, column: 9, scope: !345)
!356 = !DILocalVariable(name: "store", scope: !345, file: !3, line: 254, type: !255)
!357 = !DILocation(line: 254, column: 22, scope: !345)
!358 = !DILocation(line: 255, column: 2, scope: !345)
!359 = !DILocalVariable(name: "i", scope: !360, file: !3, line: 257, type: !42)
!360 = distinct !DILexicalBlock(scope: !345, file: !3, line: 257, column: 2)
!361 = !DILocation(line: 257, column: 14, scope: !360)
!362 = !DILocation(line: 257, column: 7, scope: !360)
!363 = !DILocation(line: 257, column: 21, scope: !364)
!364 = distinct !DILexicalBlock(scope: !360, file: !3, line: 257, column: 2)
!365 = !DILocation(line: 257, column: 22, scope: !364)
!366 = !DILocation(line: 257, column: 2, scope: !360)
!367 = !DILocation(line: 258, column: 31, scope: !368)
!368 = distinct !DILexicalBlock(scope: !364, file: !3, line: 257, column: 41)
!369 = !DILocation(line: 258, column: 34, scope: !368)
!370 = !DILocation(line: 258, column: 36, scope: !368)
!371 = !DILocation(line: 258, column: 3, scope: !368)
!372 = !DILocation(line: 259, column: 2, scope: !368)
!373 = !DILocation(line: 257, column: 37, scope: !364)
!374 = !DILocation(line: 257, column: 2, scope: !364)
!375 = distinct !{!375, !366, !376, !176}
!376 = !DILocation(line: 259, column: 2, scope: !360)
!377 = !DILocation(line: 261, column: 2, scope: !345)
!378 = !DILocation(line: 263, column: 2, scope: !345)
!379 = !DILocation(line: 266, column: 2, scope: !345)
!380 = distinct !DISubprogram(name: "kv_store_int_alloc", scope: !3, file: !3, line: 108, type: !36, scopeLine: 108, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !76)
!381 = !DILocalVariable(name: "value", arg: 1, scope: !380, file: !3, line: 108, type: !5)
!382 = !DILocation(line: 108, column: 55, scope: !380)
!383 = !DILocalVariable(name: "node", scope: !380, file: !3, line: 109, type: !384)
!384 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !8, size: 64)
!385 = !DILocation(line: 109, column: 28, scope: !380)
!386 = !DILocation(line: 109, column: 35, scope: !380)
!387 = !DILocation(line: 110, column: 6, scope: !388)
!388 = distinct !DILexicalBlock(scope: !380, file: !3, line: 110, column: 6)
!389 = !DILocation(line: 110, column: 11, scope: !388)
!390 = !DILocation(line: 110, column: 6, scope: !380)
!391 = !DILocation(line: 111, column: 3, scope: !392)
!392 = distinct !DILexicalBlock(scope: !388, file: !3, line: 110, column: 20)
!393 = !DILocalVariable(name: "value_int", scope: !380, file: !3, line: 114, type: !18)
!394 = !DILocation(line: 114, column: 35, scope: !380)
!395 = !DILocation(line: 114, column: 83, scope: !380)
!396 = !DILocation(line: 116, column: 14, scope: !380)
!397 = !DILocation(line: 116, column: 25, scope: !380)
!398 = !DILocation(line: 116, column: 2, scope: !380)
!399 = !DILocation(line: 116, column: 8, scope: !380)
!400 = !DILocation(line: 116, column: 12, scope: !380)
!401 = !DILocation(line: 117, column: 16, scope: !380)
!402 = !DILocation(line: 117, column: 27, scope: !380)
!403 = !DILocation(line: 117, column: 2, scope: !380)
!404 = !DILocation(line: 117, column: 8, scope: !380)
!405 = !DILocation(line: 117, column: 14, scope: !380)
!406 = !DILocation(line: 119, column: 10, scope: !380)
!407 = !DILocation(line: 119, column: 16, scope: !380)
!408 = !DILocation(line: 119, column: 2, scope: !380)
!409 = distinct !DISubprogram(name: "kv_store_int_hash", scope: !3, file: !3, line: 131, type: !40, scopeLine: 131, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !76)
!410 = !DILocalVariable(name: "node", arg: 1, scope: !409, file: !3, line: 131, type: !45)
!411 = !DILocation(line: 131, column: 61, scope: !409)
!412 = !DILocalVariable(name: "node_int", scope: !409, file: !3, line: 132, type: !6)
!413 = !DILocation(line: 132, column: 34, scope: !409)
!414 = !DILocation(line: 132, column: 80, scope: !409)
!415 = !DILocation(line: 133, column: 9, scope: !409)
!416 = !DILocation(line: 133, column: 19, scope: !409)
!417 = !DILocation(line: 133, column: 2, scope: !409)
!418 = distinct !DISubprogram(name: "kv_store_int_eq", scope: !3, file: !3, line: 136, type: !49, scopeLine: 136, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !76)
!419 = !DILocalVariable(name: "node", arg: 1, scope: !418, file: !3, line: 136, type: !45)
!420 = !DILocation(line: 136, column: 57, scope: !418)
!421 = !DILocalVariable(name: "arg", arg: 2, scope: !418, file: !3, line: 136, type: !5)
!422 = !DILocation(line: 136, column: 69, scope: !418)
!423 = !DILocalVariable(name: "node_int", scope: !418, file: !3, line: 137, type: !6)
!424 = !DILocation(line: 137, column: 34, scope: !418)
!425 = !DILocation(line: 137, column: 80, scope: !418)
!426 = !DILocalVariable(name: "entry", scope: !418, file: !3, line: 138, type: !18)
!427 = !DILocation(line: 138, column: 35, scope: !418)
!428 = !DILocation(line: 138, column: 79, scope: !418)
!429 = !DILocation(line: 140, column: 9, scope: !418)
!430 = !DILocation(line: 140, column: 19, scope: !418)
!431 = !DILocation(line: 140, column: 26, scope: !418)
!432 = !DILocation(line: 140, column: 33, scope: !418)
!433 = !DILocation(line: 140, column: 23, scope: !418)
!434 = !DILocation(line: 140, column: 2, scope: !418)
!435 = distinct !DISubprogram(name: "kv_store_int_free", scope: !3, file: !3, line: 143, type: !54, scopeLine: 143, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !76)
!436 = !DILocalVariable(name: "node", arg: 1, scope: !435, file: !3, line: 143, type: !14)
!437 = !DILocation(line: 143, column: 53, scope: !435)
!438 = !DILocation(line: 144, column: 7, scope: !435)
!439 = !DILocation(line: 144, column: 2, scope: !435)
!440 = !DILocation(line: 145, column: 1, scope: !435)
