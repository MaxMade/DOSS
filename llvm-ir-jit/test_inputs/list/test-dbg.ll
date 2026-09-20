; ModuleID = 'list/test.c'
source_filename = "list/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.list = type { ptr, ptr, i64 }
%struct.list_element = type { ptr, ptr }
%struct.list_int_element = type { %struct.list_element, i32 }

@.str = private unnamed_addr constant [3 x i8] c"%d\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [3 x i8] c"-h\00", align 1, !dbg !7
@.str.2 = private unnamed_addr constant [7 x i8] c"--help\00", align 1, !dbg !9
@.str.3 = private unnamed_addr constant [19 x i8] c"Usage %s: %s ARGS\0A\00", align 1, !dbg !14
@.str.4 = private unnamed_addr constant [12 x i8] c"Arguments:\0A\00", align 1, !dbg !19
@.str.5 = private unnamed_addr constant [30 x i8] c"  e: Return if list is empty\0A\00", align 1, !dbg !24
@.str.6 = private unnamed_addr constant [23 x i8] c"  s: Return list size\0A\00", align 1, !dbg !29
@.str.7 = private unnamed_addr constant [33 x i8] c"  p<NUM>: Prepend <NUM> to list\0A\00", align 1, !dbg !34
@.str.8 = private unnamed_addr constant [32 x i8] c"  a<NUM>: Append <NUM> to list\0A\00", align 1, !dbg !39
@.str.9 = private unnamed_addr constant [34 x i8] c"  f: Show front of list (if any)\0A\00", align 1, !dbg !44
@.str.10 = private unnamed_addr constant [33 x i8] c"  b: Show back of list (if any)\0A\00", align 1, !dbg !49
@.str.11 = private unnamed_addr constant [16 x i8] c"  l: Show list\0A\00", align 1, !dbg !51
@.str.12 = private unnamed_addr constant [48 x i8] c"  g<NUM>: Get value at position <NUM> (if any)\0A\00", align 1, !dbg !56
@.str.13 = private unnamed_addr constant [53 x i8] c"  r<NUM>: Remove element at position <NUM> (if any)\0A\00", align 1, !dbg !61
@.str.14 = private unnamed_addr constant [6 x i8] c"empty\00", align 1, !dbg !66
@.str.15 = private unnamed_addr constant [10 x i8] c"non-empty\00", align 1, !dbg !71
@.str.16 = private unnamed_addr constant [5 x i8] c"%lu\0A\00", align 1, !dbg !76
@.str.17 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1, !dbg !81

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @__list_callback(ptr noundef %0, ptr noundef %1) #0 !dbg !109 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !125, metadata !DIExpression()), !dbg !126
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !127, metadata !DIExpression()), !dbg !128
  call void @llvm.dbg.declare(metadata ptr %5, metadata !129, metadata !DIExpression()), !dbg !131
  %6 = load ptr, ptr %3, align 8, !dbg !132
  %7 = getelementptr inbounds %struct.list, ptr %6, i32 0, i32 0, !dbg !133
  %8 = load ptr, ptr %7, align 8, !dbg !133
  store ptr %8, ptr %5, align 8, !dbg !131
  br label %9, !dbg !134

9:                                                ; preds = %15, %2
  %10 = load ptr, ptr %5, align 8, !dbg !135
  %11 = icmp ne ptr %10, null, !dbg !137
  br i1 %11, label %12, label %19, !dbg !138

12:                                               ; preds = %9
  %13 = load ptr, ptr %4, align 8, !dbg !139
  %14 = load ptr, ptr %5, align 8, !dbg !141
  call void %13(ptr noundef %14), !dbg !139
  br label %15, !dbg !142

15:                                               ; preds = %12
  %16 = load ptr, ptr %5, align 8, !dbg !143
  %17 = getelementptr inbounds %struct.list_element, ptr %16, i32 0, i32 1, !dbg !144
  %18 = load ptr, ptr %17, align 8, !dbg !144
  store ptr %18, ptr %5, align 8, !dbg !145
  br label %9, !dbg !146, !llvm.loop !147

19:                                               ; preds = %9
  ret void, !dbg !150
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @list_init(ptr noundef %0) #0 !dbg !151 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !154, metadata !DIExpression()), !dbg !155
  %3 = load ptr, ptr %2, align 8, !dbg !156
  %4 = getelementptr inbounds %struct.list, ptr %3, i32 0, i32 0, !dbg !157
  store ptr null, ptr %4, align 8, !dbg !158
  %5 = load ptr, ptr %2, align 8, !dbg !159
  %6 = getelementptr inbounds %struct.list, ptr %5, i32 0, i32 1, !dbg !160
  store ptr null, ptr %6, align 8, !dbg !161
  %7 = load ptr, ptr %2, align 8, !dbg !162
  %8 = getelementptr inbounds %struct.list, ptr %7, i32 0, i32 2, !dbg !163
  store i64 0, ptr %8, align 8, !dbg !164
  ret void, !dbg !165
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local zeroext i1 @list_empty(ptr noundef %0) #0 !dbg !166 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !170, metadata !DIExpression()), !dbg !171
  %3 = load ptr, ptr %2, align 8, !dbg !172
  %4 = getelementptr inbounds %struct.list, ptr %3, i32 0, i32 2, !dbg !173
  %5 = load i64, ptr %4, align 8, !dbg !173
  %6 = icmp eq i64 %5, 0, !dbg !174
  ret i1 %6, !dbg !175
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i64 @list_size(ptr noundef %0) #0 !dbg !176 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !179, metadata !DIExpression()), !dbg !180
  %3 = load ptr, ptr %2, align 8, !dbg !181
  %4 = getelementptr inbounds %struct.list, ptr %3, i32 0, i32 2, !dbg !182
  %5 = load i64, ptr %4, align 8, !dbg !182
  ret i64 %5, !dbg !183
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @list_clear(ptr noundef %0) #0 !dbg !184 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  %4 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !185, metadata !DIExpression()), !dbg !186
  call void @llvm.dbg.declare(metadata ptr %3, metadata !187, metadata !DIExpression()), !dbg !188
  %5 = load ptr, ptr %2, align 8, !dbg !189
  %6 = call i64 @list_size(ptr noundef %5), !dbg !190
  store i64 %6, ptr %3, align 8, !dbg !188
  call void @llvm.dbg.declare(metadata ptr %4, metadata !191, metadata !DIExpression()), !dbg !193
  store i64 0, ptr %4, align 8, !dbg !193
  br label %7, !dbg !194

7:                                                ; preds = %16, %1
  %8 = load i64, ptr %4, align 8, !dbg !195
  %9 = load i64, ptr %3, align 8, !dbg !197
  %10 = icmp ult i64 %8, %9, !dbg !198
  br i1 %10, label %11, label %19, !dbg !199

11:                                               ; preds = %7
  %12 = load ptr, ptr %2, align 8, !dbg !200
  %13 = load ptr, ptr %2, align 8, !dbg !202
  %14 = call ptr @__list_front(ptr noundef %13), !dbg !203
  %15 = call ptr @__list_remove(ptr noundef %12, ptr noundef %14), !dbg !204
  br label %16, !dbg !205

16:                                               ; preds = %11
  %17 = load i64, ptr %4, align 8, !dbg !206
  %18 = add i64 %17, 1, !dbg !206
  store i64 %18, ptr %4, align 8, !dbg !206
  br label %7, !dbg !207, !llvm.loop !208

19:                                               ; preds = %7
  ret void, !dbg !210
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @__list_remove(ptr noundef %0, ptr noundef %1) #0 !dbg !211 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !214, metadata !DIExpression()), !dbg !215
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !216, metadata !DIExpression()), !dbg !217
  %7 = load ptr, ptr %3, align 8, !dbg !218
  %8 = getelementptr inbounds %struct.list, ptr %7, i32 0, i32 2, !dbg !219
  %9 = load i64, ptr %8, align 8, !dbg !220
  %10 = add i64 %9, -1, !dbg !220
  store i64 %10, ptr %8, align 8, !dbg !220
  call void @llvm.dbg.declare(metadata ptr %5, metadata !221, metadata !DIExpression()), !dbg !222
  %11 = load ptr, ptr %4, align 8, !dbg !223
  %12 = getelementptr inbounds %struct.list_element, ptr %11, i32 0, i32 0, !dbg !224
  %13 = load ptr, ptr %12, align 8, !dbg !224
  store ptr %13, ptr %5, align 8, !dbg !222
  call void @llvm.dbg.declare(metadata ptr %6, metadata !225, metadata !DIExpression()), !dbg !226
  %14 = load ptr, ptr %4, align 8, !dbg !227
  %15 = getelementptr inbounds %struct.list_element, ptr %14, i32 0, i32 1, !dbg !228
  %16 = load ptr, ptr %15, align 8, !dbg !228
  store ptr %16, ptr %6, align 8, !dbg !226
  %17 = load ptr, ptr %6, align 8, !dbg !229
  %18 = icmp ne ptr %17, null, !dbg !231
  br i1 %18, label %19, label %23, !dbg !232

19:                                               ; preds = %2
  %20 = load ptr, ptr %5, align 8, !dbg !233
  %21 = load ptr, ptr %6, align 8, !dbg !235
  %22 = getelementptr inbounds %struct.list_element, ptr %21, i32 0, i32 0, !dbg !236
  store ptr %20, ptr %22, align 8, !dbg !237
  br label %27, !dbg !238

23:                                               ; preds = %2
  %24 = load ptr, ptr %5, align 8, !dbg !239
  %25 = load ptr, ptr %3, align 8, !dbg !241
  %26 = getelementptr inbounds %struct.list, ptr %25, i32 0, i32 1, !dbg !242
  store ptr %24, ptr %26, align 8, !dbg !243
  br label %27

27:                                               ; preds = %23, %19
  %28 = load ptr, ptr %5, align 8, !dbg !244
  %29 = icmp ne ptr %28, null, !dbg !246
  br i1 %29, label %30, label %34, !dbg !247

30:                                               ; preds = %27
  %31 = load ptr, ptr %6, align 8, !dbg !248
  %32 = load ptr, ptr %5, align 8, !dbg !250
  %33 = getelementptr inbounds %struct.list_element, ptr %32, i32 0, i32 1, !dbg !251
  store ptr %31, ptr %33, align 8, !dbg !252
  br label %38, !dbg !253

34:                                               ; preds = %27
  %35 = load ptr, ptr %6, align 8, !dbg !254
  %36 = load ptr, ptr %3, align 8, !dbg !256
  %37 = getelementptr inbounds %struct.list, ptr %36, i32 0, i32 0, !dbg !257
  store ptr %35, ptr %37, align 8, !dbg !258
  br label %38

38:                                               ; preds = %34, %30
  %39 = load ptr, ptr %4, align 8, !dbg !259
  %40 = getelementptr inbounds %struct.list_element, ptr %39, i32 0, i32 1, !dbg !260
  store ptr null, ptr %40, align 8, !dbg !261
  %41 = load ptr, ptr %4, align 8, !dbg !262
  %42 = getelementptr inbounds %struct.list_element, ptr %41, i32 0, i32 0, !dbg !263
  store ptr null, ptr %42, align 8, !dbg !264
  %43 = load ptr, ptr %4, align 8, !dbg !265
  ret ptr %43, !dbg !266
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @__list_front(ptr noundef %0) #0 !dbg !267 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !270, metadata !DIExpression()), !dbg !271
  %3 = load ptr, ptr %2, align 8, !dbg !272
  %4 = getelementptr inbounds %struct.list, ptr %3, i32 0, i32 0, !dbg !273
  %5 = load ptr, ptr %4, align 8, !dbg !273
  ret ptr %5, !dbg !274
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @list_int_front(ptr noundef %0) #0 !dbg !275 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !279, metadata !DIExpression()), !dbg !280
  call void @llvm.dbg.declare(metadata ptr %4, metadata !281, metadata !DIExpression()), !dbg !282
  %5 = load ptr, ptr %3, align 8, !dbg !283
  %6 = call ptr @__list_front(ptr noundef %5), !dbg !284
  store ptr %6, ptr %4, align 8, !dbg !282
  %7 = load ptr, ptr %4, align 8, !dbg !285
  %8 = icmp eq ptr %7, null, !dbg !287
  br i1 %8, label %9, label %10, !dbg !288

9:                                                ; preds = %1
  store ptr null, ptr %2, align 8, !dbg !289
  br label %13, !dbg !289

10:                                               ; preds = %1
  %11 = load ptr, ptr %4, align 8, !dbg !291
  %12 = getelementptr inbounds %struct.list_int_element, ptr %11, i32 0, i32 1, !dbg !292
  store ptr %12, ptr %2, align 8, !dbg !293
  br label %13, !dbg !293

13:                                               ; preds = %10, %9
  %14 = load ptr, ptr %2, align 8, !dbg !294
  ret ptr %14, !dbg !294
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @list_int_back(ptr noundef %0) #0 !dbg !295 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !296, metadata !DIExpression()), !dbg !297
  call void @llvm.dbg.declare(metadata ptr %4, metadata !298, metadata !DIExpression()), !dbg !299
  %5 = load ptr, ptr %3, align 8, !dbg !300
  %6 = call ptr @__list_back(ptr noundef %5), !dbg !301
  store ptr %6, ptr %4, align 8, !dbg !299
  %7 = load ptr, ptr %4, align 8, !dbg !302
  %8 = icmp eq ptr %7, null, !dbg !304
  br i1 %8, label %9, label %10, !dbg !305

9:                                                ; preds = %1
  store ptr null, ptr %2, align 8, !dbg !306
  br label %13, !dbg !306

10:                                               ; preds = %1
  %11 = load ptr, ptr %4, align 8, !dbg !308
  %12 = getelementptr inbounds %struct.list_int_element, ptr %11, i32 0, i32 1, !dbg !309
  store ptr %12, ptr %2, align 8, !dbg !310
  br label %13, !dbg !310

13:                                               ; preds = %10, %9
  %14 = load ptr, ptr %2, align 8, !dbg !311
  ret ptr %14, !dbg !311
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @__list_back(ptr noundef %0) #0 !dbg !312 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !313, metadata !DIExpression()), !dbg !314
  %3 = load ptr, ptr %2, align 8, !dbg !315
  %4 = getelementptr inbounds %struct.list, ptr %3, i32 0, i32 1, !dbg !316
  %5 = load ptr, ptr %4, align 8, !dbg !316
  ret ptr %5, !dbg !317
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @list_int_push_front(ptr noundef %0, i32 noundef %1) #0 !dbg !318 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !321, metadata !DIExpression()), !dbg !322
  store i32 %1, ptr %5, align 4
  call void @llvm.dbg.declare(metadata ptr %5, metadata !323, metadata !DIExpression()), !dbg !324
  call void @llvm.dbg.declare(metadata ptr %6, metadata !325, metadata !DIExpression()), !dbg !326
  %7 = call noalias ptr @malloc(i64 noundef 24) #6, !dbg !327
  store ptr %7, ptr %6, align 8, !dbg !326
  %8 = load ptr, ptr %6, align 8, !dbg !328
  %9 = icmp eq ptr %8, null, !dbg !330
  br i1 %9, label %10, label %11, !dbg !331

10:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !332
  br label %18, !dbg !332

11:                                               ; preds = %2
  %12 = load i32, ptr %5, align 4, !dbg !334
  %13 = load ptr, ptr %6, align 8, !dbg !335
  %14 = getelementptr inbounds %struct.list_int_element, ptr %13, i32 0, i32 1, !dbg !336
  store i32 %12, ptr %14, align 8, !dbg !337
  %15 = load ptr, ptr %4, align 8, !dbg !338
  %16 = load ptr, ptr %6, align 8, !dbg !339
  %17 = getelementptr inbounds %struct.list_int_element, ptr %16, i32 0, i32 0, !dbg !340
  call void @__list_push_front(ptr noundef %15, ptr noundef %17), !dbg !341
  store i32 0, ptr %3, align 4, !dbg !342
  br label %18, !dbg !342

18:                                               ; preds = %11, %10
  %19 = load i32, ptr %3, align 4, !dbg !343
  ret i32 %19, !dbg !343
}

; Function Attrs: nounwind allocsize(0)
declare noalias ptr @malloc(i64 noundef) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal void @__list_push_front(ptr noundef %0, ptr noundef %1) #0 !dbg !344 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !347, metadata !DIExpression()), !dbg !348
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !349, metadata !DIExpression()), !dbg !350
  %5 = load ptr, ptr %3, align 8, !dbg !351
  %6 = getelementptr inbounds %struct.list, ptr %5, i32 0, i32 2, !dbg !352
  %7 = load i64, ptr %6, align 8, !dbg !353
  %8 = add i64 %7, 1, !dbg !353
  store i64 %8, ptr %6, align 8, !dbg !353
  %9 = load ptr, ptr %4, align 8, !dbg !354
  %10 = getelementptr inbounds %struct.list_element, ptr %9, i32 0, i32 0, !dbg !355
  store ptr null, ptr %10, align 8, !dbg !356
  %11 = load ptr, ptr %3, align 8, !dbg !357
  %12 = getelementptr inbounds %struct.list, ptr %11, i32 0, i32 0, !dbg !358
  %13 = load ptr, ptr %12, align 8, !dbg !358
  %14 = load ptr, ptr %4, align 8, !dbg !359
  %15 = getelementptr inbounds %struct.list_element, ptr %14, i32 0, i32 1, !dbg !360
  store ptr %13, ptr %15, align 8, !dbg !361
  %16 = load ptr, ptr %3, align 8, !dbg !362
  %17 = getelementptr inbounds %struct.list, ptr %16, i32 0, i32 0, !dbg !364
  %18 = load ptr, ptr %17, align 8, !dbg !364
  %19 = icmp ne ptr %18, null, !dbg !365
  br i1 %19, label %20, label %26, !dbg !366

20:                                               ; preds = %2
  %21 = load ptr, ptr %4, align 8, !dbg !367
  %22 = load ptr, ptr %3, align 8, !dbg !369
  %23 = getelementptr inbounds %struct.list, ptr %22, i32 0, i32 0, !dbg !370
  %24 = load ptr, ptr %23, align 8, !dbg !370
  %25 = getelementptr inbounds %struct.list_element, ptr %24, i32 0, i32 0, !dbg !371
  store ptr %21, ptr %25, align 8, !dbg !372
  br label %30, !dbg !373

26:                                               ; preds = %2
  %27 = load ptr, ptr %4, align 8, !dbg !374
  %28 = load ptr, ptr %3, align 8, !dbg !376
  %29 = getelementptr inbounds %struct.list, ptr %28, i32 0, i32 1, !dbg !377
  store ptr %27, ptr %29, align 8, !dbg !378
  br label %30

30:                                               ; preds = %26, %20
  %31 = load ptr, ptr %4, align 8, !dbg !379
  %32 = load ptr, ptr %3, align 8, !dbg !380
  %33 = getelementptr inbounds %struct.list, ptr %32, i32 0, i32 0, !dbg !381
  store ptr %31, ptr %33, align 8, !dbg !382
  ret void, !dbg !383
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @list_int_push_back(ptr noundef %0, i32 noundef %1) #0 !dbg !384 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !385, metadata !DIExpression()), !dbg !386
  store i32 %1, ptr %5, align 4
  call void @llvm.dbg.declare(metadata ptr %5, metadata !387, metadata !DIExpression()), !dbg !388
  call void @llvm.dbg.declare(metadata ptr %6, metadata !389, metadata !DIExpression()), !dbg !390
  %7 = call noalias ptr @malloc(i64 noundef 24) #6, !dbg !391
  store ptr %7, ptr %6, align 8, !dbg !390
  %8 = load ptr, ptr %6, align 8, !dbg !392
  %9 = icmp eq ptr %8, null, !dbg !394
  br i1 %9, label %10, label %11, !dbg !395

10:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !396
  br label %18, !dbg !396

11:                                               ; preds = %2
  %12 = load i32, ptr %5, align 4, !dbg !398
  %13 = load ptr, ptr %6, align 8, !dbg !399
  %14 = getelementptr inbounds %struct.list_int_element, ptr %13, i32 0, i32 1, !dbg !400
  store i32 %12, ptr %14, align 8, !dbg !401
  %15 = load ptr, ptr %4, align 8, !dbg !402
  %16 = load ptr, ptr %6, align 8, !dbg !403
  %17 = getelementptr inbounds %struct.list_int_element, ptr %16, i32 0, i32 0, !dbg !404
  call void @__list_push_back(ptr noundef %15, ptr noundef %17), !dbg !405
  store i32 0, ptr %3, align 4, !dbg !406
  br label %18, !dbg !406

18:                                               ; preds = %11, %10
  %19 = load i32, ptr %3, align 4, !dbg !407
  ret i32 %19, !dbg !407
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @__list_push_back(ptr noundef %0, ptr noundef %1) #0 !dbg !408 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !409, metadata !DIExpression()), !dbg !410
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !411, metadata !DIExpression()), !dbg !412
  %5 = load ptr, ptr %3, align 8, !dbg !413
  %6 = getelementptr inbounds %struct.list, ptr %5, i32 0, i32 2, !dbg !414
  %7 = load i64, ptr %6, align 8, !dbg !415
  %8 = add i64 %7, 1, !dbg !415
  store i64 %8, ptr %6, align 8, !dbg !415
  %9 = load ptr, ptr %4, align 8, !dbg !416
  %10 = getelementptr inbounds %struct.list_element, ptr %9, i32 0, i32 1, !dbg !417
  store ptr null, ptr %10, align 8, !dbg !418
  %11 = load ptr, ptr %3, align 8, !dbg !419
  %12 = getelementptr inbounds %struct.list, ptr %11, i32 0, i32 1, !dbg !420
  %13 = load ptr, ptr %12, align 8, !dbg !420
  %14 = load ptr, ptr %4, align 8, !dbg !421
  %15 = getelementptr inbounds %struct.list_element, ptr %14, i32 0, i32 0, !dbg !422
  store ptr %13, ptr %15, align 8, !dbg !423
  %16 = load ptr, ptr %3, align 8, !dbg !424
  %17 = getelementptr inbounds %struct.list, ptr %16, i32 0, i32 1, !dbg !426
  %18 = load ptr, ptr %17, align 8, !dbg !426
  %19 = icmp ne ptr %18, null, !dbg !427
  br i1 %19, label %20, label %26, !dbg !428

20:                                               ; preds = %2
  %21 = load ptr, ptr %4, align 8, !dbg !429
  %22 = load ptr, ptr %3, align 8, !dbg !431
  %23 = getelementptr inbounds %struct.list, ptr %22, i32 0, i32 1, !dbg !432
  %24 = load ptr, ptr %23, align 8, !dbg !432
  %25 = getelementptr inbounds %struct.list_element, ptr %24, i32 0, i32 1, !dbg !433
  store ptr %21, ptr %25, align 8, !dbg !434
  br label %30, !dbg !435

26:                                               ; preds = %2
  %27 = load ptr, ptr %4, align 8, !dbg !436
  %28 = load ptr, ptr %3, align 8, !dbg !438
  %29 = getelementptr inbounds %struct.list, ptr %28, i32 0, i32 0, !dbg !439
  store ptr %27, ptr %29, align 8, !dbg !440
  br label %30

30:                                               ; preds = %26, %20
  %31 = load ptr, ptr %4, align 8, !dbg !441
  %32 = load ptr, ptr %3, align 8, !dbg !442
  %33 = getelementptr inbounds %struct.list, ptr %32, i32 0, i32 1, !dbg !443
  store ptr %31, ptr %33, align 8, !dbg !444
  ret void, !dbg !445
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @list_int_get(ptr noundef %0, i64 noundef %1) #0 !dbg !446 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i64, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !449, metadata !DIExpression()), !dbg !450
  store i64 %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !451, metadata !DIExpression()), !dbg !452
  call void @llvm.dbg.declare(metadata ptr %6, metadata !453, metadata !DIExpression()), !dbg !454
  %7 = load ptr, ptr %4, align 8, !dbg !455
  %8 = load i64, ptr %5, align 8, !dbg !456
  %9 = call ptr @__list_get(ptr noundef %7, i64 noundef %8), !dbg !457
  store ptr %9, ptr %6, align 8, !dbg !454
  %10 = load ptr, ptr %6, align 8, !dbg !458
  %11 = icmp ne ptr %10, null, !dbg !460
  br i1 %11, label %12, label %15, !dbg !461

12:                                               ; preds = %2
  %13 = load ptr, ptr %6, align 8, !dbg !462
  %14 = getelementptr inbounds %struct.list_int_element, ptr %13, i32 0, i32 1, !dbg !464
  store ptr %14, ptr %3, align 8, !dbg !465
  br label %16, !dbg !465

15:                                               ; preds = %2
  store ptr null, ptr %3, align 8, !dbg !466
  br label %16, !dbg !466

16:                                               ; preds = %15, %12
  %17 = load ptr, ptr %3, align 8, !dbg !467
  ret ptr %17, !dbg !467
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @__list_get(ptr noundef %0, i64 noundef %1) #0 !dbg !468 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i64, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i64, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !471, metadata !DIExpression()), !dbg !472
  store i64 %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !473, metadata !DIExpression()), !dbg !474
  %8 = load i64, ptr %5, align 8, !dbg !475
  %9 = load ptr, ptr %4, align 8, !dbg !477
  %10 = getelementptr inbounds %struct.list, ptr %9, i32 0, i32 2, !dbg !478
  %11 = load i64, ptr %10, align 8, !dbg !478
  %12 = icmp uge i64 %8, %11, !dbg !479
  br i1 %12, label %13, label %14, !dbg !480

13:                                               ; preds = %2
  store ptr null, ptr %3, align 8, !dbg !481
  br label %31, !dbg !481

14:                                               ; preds = %2
  call void @llvm.dbg.declare(metadata ptr %6, metadata !483, metadata !DIExpression()), !dbg !484
  %15 = load ptr, ptr %4, align 8, !dbg !485
  %16 = getelementptr inbounds %struct.list, ptr %15, i32 0, i32 0, !dbg !486
  %17 = load ptr, ptr %16, align 8, !dbg !486
  store ptr %17, ptr %6, align 8, !dbg !484
  call void @llvm.dbg.declare(metadata ptr %7, metadata !487, metadata !DIExpression()), !dbg !489
  store i64 0, ptr %7, align 8, !dbg !489
  br label %18, !dbg !490

18:                                               ; preds = %26, %14
  %19 = load i64, ptr %7, align 8, !dbg !491
  %20 = load i64, ptr %5, align 8, !dbg !493
  %21 = icmp ult i64 %19, %20, !dbg !494
  br i1 %21, label %22, label %29, !dbg !495

22:                                               ; preds = %18
  %23 = load ptr, ptr %6, align 8, !dbg !496
  %24 = getelementptr inbounds %struct.list_element, ptr %23, i32 0, i32 1, !dbg !498
  %25 = load ptr, ptr %24, align 8, !dbg !498
  store ptr %25, ptr %6, align 8, !dbg !499
  br label %26, !dbg !500

26:                                               ; preds = %22
  %27 = load i64, ptr %7, align 8, !dbg !501
  %28 = add i64 %27, 1, !dbg !501
  store i64 %28, ptr %7, align 8, !dbg !501
  br label %18, !dbg !502, !llvm.loop !503

29:                                               ; preds = %18
  %30 = load ptr, ptr %6, align 8, !dbg !505
  store ptr %30, ptr %3, align 8, !dbg !506
  br label %31, !dbg !506

31:                                               ; preds = %29, %13
  %32 = load ptr, ptr %3, align 8, !dbg !507
  ret ptr %32, !dbg !507
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @list_int_remove(ptr noundef %0, i64 noundef %1) #0 !dbg !508 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i64, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !511, metadata !DIExpression()), !dbg !512
  store i64 %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !513, metadata !DIExpression()), !dbg !514
  call void @llvm.dbg.declare(metadata ptr %6, metadata !515, metadata !DIExpression()), !dbg !516
  %7 = load ptr, ptr %4, align 8, !dbg !517
  %8 = load i64, ptr %5, align 8, !dbg !518
  %9 = call ptr @__list_get(ptr noundef %7, i64 noundef %8), !dbg !519
  store ptr %9, ptr %6, align 8, !dbg !516
  %10 = load ptr, ptr %6, align 8, !dbg !520
  %11 = icmp ne ptr %10, null, !dbg !520
  br i1 %11, label %12, label %17, !dbg !522

12:                                               ; preds = %2
  %13 = load ptr, ptr %4, align 8, !dbg !523
  %14 = load ptr, ptr %6, align 8, !dbg !525
  %15 = call ptr @__list_remove(ptr noundef %13, ptr noundef %14), !dbg !526
  %16 = load ptr, ptr %6, align 8, !dbg !527
  call void @free(ptr noundef %16) #7, !dbg !528
  store i32 0, ptr %3, align 4, !dbg !529
  br label %18, !dbg !529

17:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !530
  br label %18, !dbg !530

18:                                               ; preds = %17, %12
  %19 = load i32, ptr %3, align 4, !dbg !531
  ret i32 %19, !dbg !531
}

; Function Attrs: nounwind
declare void @free(ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @__list_int_print_helper(ptr noundef %0) #0 !dbg !532 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !533, metadata !DIExpression()), !dbg !534
  call void @llvm.dbg.declare(metadata ptr %3, metadata !535, metadata !DIExpression()), !dbg !536
  %4 = load ptr, ptr %2, align 8, !dbg !537
  store ptr %4, ptr %3, align 8, !dbg !536
  %5 = load ptr, ptr %3, align 8, !dbg !538
  %6 = getelementptr inbounds %struct.list_int_element, ptr %5, i32 0, i32 1, !dbg !539
  %7 = load i32, ptr %6, align 8, !dbg !539
  %8 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %7), !dbg !540
  %9 = load ptr, ptr %3, align 8, !dbg !541
  %10 = getelementptr inbounds %struct.list_int_element, ptr %9, i32 0, i32 0, !dbg !543
  %11 = getelementptr inbounds %struct.list_element, ptr %10, i32 0, i32 1, !dbg !544
  %12 = load ptr, ptr %11, align 8, !dbg !544
  %13 = icmp ne ptr %12, null, !dbg !541
  br i1 %13, label %14, label %16, !dbg !545

14:                                               ; preds = %1
  %15 = call i32 @putchar(i32 noundef 32), !dbg !546
  br label %18, !dbg !548

16:                                               ; preds = %1
  %17 = call i32 @putchar(i32 noundef 10), !dbg !549
  br label %18

18:                                               ; preds = %16, %14
  ret void, !dbg !551
}

declare i32 @printf(ptr noundef, ...) #4

declare i32 @putchar(i32 noundef) #4

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @list_int_print(ptr noundef %0) #0 !dbg !552 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !553, metadata !DIExpression()), !dbg !554
  %3 = load ptr, ptr %2, align 8, !dbg !555
  call void @__list_callback(ptr noundef %3, ptr noundef @__list_int_print_helper), !dbg !556
  ret void, !dbg !557
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !558 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca %struct.list, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !563, metadata !DIExpression()), !dbg !564
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !565, metadata !DIExpression()), !dbg !566
  %10 = load i32, ptr %4, align 4, !dbg !567
  %11 = icmp eq i32 %10, 1, !dbg !569
  br i1 %11, label %24, label %12, !dbg !570

12:                                               ; preds = %2
  %13 = load ptr, ptr %5, align 8, !dbg !571
  %14 = getelementptr inbounds ptr, ptr %13, i64 1, !dbg !571
  %15 = load ptr, ptr %14, align 8, !dbg !571
  %16 = call i32 @strcmp(ptr noundef %15, ptr noundef @.str.1) #8, !dbg !572
  %17 = icmp eq i32 %16, 0, !dbg !573
  br i1 %17, label %24, label %18, !dbg !574

18:                                               ; preds = %12
  %19 = load ptr, ptr %5, align 8, !dbg !575
  %20 = getelementptr inbounds ptr, ptr %19, i64 1, !dbg !575
  %21 = load ptr, ptr %20, align 8, !dbg !575
  %22 = call i32 @strcmp(ptr noundef %21, ptr noundef @.str.2) #8, !dbg !576
  %23 = icmp eq i32 %22, 0, !dbg !577
  br i1 %23, label %24, label %42, !dbg !578

24:                                               ; preds = %18, %12, %2
  %25 = load ptr, ptr %5, align 8, !dbg !579
  %26 = getelementptr inbounds ptr, ptr %25, i64 0, !dbg !579
  %27 = load ptr, ptr %26, align 8, !dbg !579
  %28 = load ptr, ptr %5, align 8, !dbg !581
  %29 = getelementptr inbounds ptr, ptr %28, i64 0, !dbg !581
  %30 = load ptr, ptr %29, align 8, !dbg !581
  %31 = call i32 (ptr, ...) @printf(ptr noundef @.str.3, ptr noundef %27, ptr noundef %30), !dbg !582
  %32 = call i32 (ptr, ...) @printf(ptr noundef @.str.4), !dbg !583
  %33 = call i32 (ptr, ...) @printf(ptr noundef @.str.5), !dbg !584
  %34 = call i32 (ptr, ...) @printf(ptr noundef @.str.6), !dbg !585
  %35 = call i32 (ptr, ...) @printf(ptr noundef @.str.7), !dbg !586
  %36 = call i32 (ptr, ...) @printf(ptr noundef @.str.8), !dbg !587
  %37 = call i32 (ptr, ...) @printf(ptr noundef @.str.9), !dbg !588
  %38 = call i32 (ptr, ...) @printf(ptr noundef @.str.10), !dbg !589
  %39 = call i32 (ptr, ...) @printf(ptr noundef @.str.11), !dbg !590
  %40 = call i32 (ptr, ...) @printf(ptr noundef @.str.12), !dbg !591
  %41 = call i32 (ptr, ...) @printf(ptr noundef @.str.13), !dbg !592
  store i32 -1, ptr %3, align 4, !dbg !593
  br label %126, !dbg !593

42:                                               ; preds = %18
  call void @llvm.dbg.declare(metadata ptr %6, metadata !594, metadata !DIExpression()), !dbg !595
  call void @list_init(ptr noundef %6), !dbg !596
  call void @llvm.dbg.declare(metadata ptr %7, metadata !597, metadata !DIExpression()), !dbg !599
  store i32 1, ptr %7, align 4, !dbg !599
  br label %43, !dbg !600

43:                                               ; preds = %122, %42
  %44 = load i32, ptr %7, align 4, !dbg !601
  %45 = load i32, ptr %4, align 4, !dbg !603
  %46 = icmp slt i32 %44, %45, !dbg !604
  br i1 %46, label %47, label %125, !dbg !605

47:                                               ; preds = %43
  %48 = load ptr, ptr %5, align 8, !dbg !606
  %49 = load i32, ptr %7, align 4, !dbg !608
  %50 = sext i32 %49 to i64, !dbg !606
  %51 = getelementptr inbounds ptr, ptr %48, i64 %50, !dbg !606
  %52 = load ptr, ptr %51, align 8, !dbg !606
  %53 = getelementptr inbounds i8, ptr %52, i64 0, !dbg !606
  %54 = load i8, ptr %53, align 1, !dbg !606
  %55 = sext i8 %54 to i32, !dbg !606
  switch i32 %55, label %120 [
    i32 101, label %56
    i32 115, label %63
    i32 112, label %66
    i32 97, label %78
    i32 102, label %90
    i32 98, label %99
    i32 108, label %108
    i32 114, label %109
    i32 99, label %119
  ], !dbg !609

56:                                               ; preds = %47
  %57 = call zeroext i1 @list_empty(ptr noundef %6), !dbg !610
  br i1 %57, label %58, label %60, !dbg !613

58:                                               ; preds = %56
  %59 = call i32 @puts(ptr noundef @.str.14), !dbg !614
  br label %62, !dbg !616

60:                                               ; preds = %56
  %61 = call i32 @puts(ptr noundef @.str.15), !dbg !617
  br label %62

62:                                               ; preds = %60, %58
  br label %121, !dbg !619

63:                                               ; preds = %47
  %64 = call i64 @list_size(ptr noundef %6), !dbg !620
  %65 = call i32 (ptr, ...) @printf(ptr noundef @.str.16, i64 noundef %64), !dbg !621
  br label %121, !dbg !622

66:                                               ; preds = %47
  %67 = load ptr, ptr %5, align 8, !dbg !623
  %68 = load i32, ptr %7, align 4, !dbg !625
  %69 = sext i32 %68 to i64, !dbg !623
  %70 = getelementptr inbounds ptr, ptr %67, i64 %69, !dbg !623
  %71 = load ptr, ptr %70, align 8, !dbg !623
  %72 = getelementptr inbounds i8, ptr %71, i64 1, !dbg !623
  %73 = call i32 @atoi(ptr noundef %72) #8, !dbg !626
  %74 = call i32 @list_int_push_front(ptr noundef %6, i32 noundef %73), !dbg !627
  %75 = icmp ne i32 %74, 0, !dbg !628
  br i1 %75, label %76, label %77, !dbg !629

76:                                               ; preds = %66
  store i32 -1, ptr %3, align 4, !dbg !630
  br label %126, !dbg !630

77:                                               ; preds = %66
  br label %121, !dbg !632

78:                                               ; preds = %47
  %79 = load ptr, ptr %5, align 8, !dbg !633
  %80 = load i32, ptr %7, align 4, !dbg !635
  %81 = sext i32 %80 to i64, !dbg !633
  %82 = getelementptr inbounds ptr, ptr %79, i64 %81, !dbg !633
  %83 = load ptr, ptr %82, align 8, !dbg !633
  %84 = getelementptr inbounds i8, ptr %83, i64 1, !dbg !633
  %85 = call i32 @atoi(ptr noundef %84) #8, !dbg !636
  %86 = call i32 @list_int_push_back(ptr noundef %6, i32 noundef %85), !dbg !637
  %87 = icmp ne i32 %86, 0, !dbg !638
  br i1 %87, label %88, label %89, !dbg !639

88:                                               ; preds = %78
  store i32 -1, ptr %3, align 4, !dbg !640
  br label %126, !dbg !640

89:                                               ; preds = %78
  br label %121, !dbg !642

90:                                               ; preds = %47
  call void @llvm.dbg.declare(metadata ptr %8, metadata !643, metadata !DIExpression()), !dbg !645
  %91 = call ptr @list_int_front(ptr noundef %6), !dbg !646
  store ptr %91, ptr %8, align 8, !dbg !645
  %92 = load ptr, ptr %8, align 8, !dbg !647
  %93 = icmp ne ptr %92, null, !dbg !649
  br i1 %93, label %94, label %98, !dbg !650

94:                                               ; preds = %90
  %95 = load ptr, ptr %8, align 8, !dbg !651
  %96 = load i32, ptr %95, align 4, !dbg !653
  %97 = call i32 (ptr, ...) @printf(ptr noundef @.str.17, i32 noundef %96), !dbg !654
  br label %98, !dbg !655

98:                                               ; preds = %94, %90
  br label %121, !dbg !656

99:                                               ; preds = %47
  call void @llvm.dbg.declare(metadata ptr %9, metadata !657, metadata !DIExpression()), !dbg !659
  %100 = call ptr @list_int_back(ptr noundef %6), !dbg !660
  store ptr %100, ptr %9, align 8, !dbg !659
  %101 = load ptr, ptr %9, align 8, !dbg !661
  %102 = icmp ne ptr %101, null, !dbg !663
  br i1 %102, label %103, label %107, !dbg !664

103:                                              ; preds = %99
  %104 = load ptr, ptr %9, align 8, !dbg !665
  %105 = load i32, ptr %104, align 4, !dbg !667
  %106 = call i32 (ptr, ...) @printf(ptr noundef @.str.17, i32 noundef %105), !dbg !668
  br label %107, !dbg !669

107:                                              ; preds = %103, %99
  br label %121, !dbg !670

108:                                              ; preds = %47
  call void @list_int_print(ptr noundef %6), !dbg !671
  br label %121, !dbg !672

109:                                              ; preds = %47
  %110 = load ptr, ptr %5, align 8, !dbg !673
  %111 = load i32, ptr %7, align 4, !dbg !674
  %112 = sext i32 %111 to i64, !dbg !673
  %113 = getelementptr inbounds ptr, ptr %110, i64 %112, !dbg !673
  %114 = load ptr, ptr %113, align 8, !dbg !673
  %115 = getelementptr inbounds i8, ptr %114, i64 1, !dbg !673
  %116 = call i32 @atoi(ptr noundef %115) #8, !dbg !675
  %117 = sext i32 %116 to i64, !dbg !675
  %118 = call i32 @list_int_remove(ptr noundef %6, i64 noundef %117), !dbg !676
  br label %121, !dbg !677

119:                                              ; preds = %47
  call void @list_clear(ptr noundef %6), !dbg !678
  br label %121, !dbg !679

120:                                              ; preds = %47
  br label %121, !dbg !680

121:                                              ; preds = %120, %119, %109, %108, %107, %98, %89, %77, %63, %62
  br label %122, !dbg !681

122:                                              ; preds = %121
  %123 = load i32, ptr %7, align 4, !dbg !682
  %124 = add nsw i32 %123, 1, !dbg !682
  store i32 %124, ptr %7, align 4, !dbg !682
  br label %43, !dbg !683, !llvm.loop !684

125:                                              ; preds = %43
  store i32 0, ptr %3, align 4, !dbg !686
  br label %126, !dbg !686

126:                                              ; preds = %125, %88, %76, %24
  %127 = load i32, ptr %3, align 4, !dbg !687
  ret i32 %127, !dbg !687
}

; Function Attrs: nounwind willreturn memory(read)
declare i32 @strcmp(ptr noundef, ptr noundef) #5

declare i32 @puts(ptr noundef) #4

; Function Attrs: nounwind willreturn memory(read)
declare i32 @atoi(ptr noundef) #5

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind allocsize(0) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { nounwind willreturn memory(read) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { nounwind allocsize(0) }
attributes #7 = { nounwind }
attributes #8 = { nounwind willreturn memory(read) }

!llvm.dbg.cu = !{!86}
!llvm.module.flags = !{!101, !102, !103, !104, !105, !106, !107}
!llvm.ident = !{!108}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 244, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "list/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "a6cf43edbc172d6fa2eaeef5725ec2a6")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 24, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 3)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 258, type: !3, isLocal: true, isDefinition: true)
!9 = !DIGlobalVariableExpression(var: !10, expr: !DIExpression())
!10 = distinct !DIGlobalVariable(scope: null, file: !2, line: 258, type: !11, isLocal: true, isDefinition: true)
!11 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 56, elements: !12)
!12 = !{!13}
!13 = !DISubrange(count: 7)
!14 = !DIGlobalVariableExpression(var: !15, expr: !DIExpression())
!15 = distinct !DIGlobalVariable(scope: null, file: !2, line: 259, type: !16, isLocal: true, isDefinition: true)
!16 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 152, elements: !17)
!17 = !{!18}
!18 = !DISubrange(count: 19)
!19 = !DIGlobalVariableExpression(var: !20, expr: !DIExpression())
!20 = distinct !DIGlobalVariable(scope: null, file: !2, line: 260, type: !21, isLocal: true, isDefinition: true)
!21 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 96, elements: !22)
!22 = !{!23}
!23 = !DISubrange(count: 12)
!24 = !DIGlobalVariableExpression(var: !25, expr: !DIExpression())
!25 = distinct !DIGlobalVariable(scope: null, file: !2, line: 261, type: !26, isLocal: true, isDefinition: true)
!26 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 240, elements: !27)
!27 = !{!28}
!28 = !DISubrange(count: 30)
!29 = !DIGlobalVariableExpression(var: !30, expr: !DIExpression())
!30 = distinct !DIGlobalVariable(scope: null, file: !2, line: 262, type: !31, isLocal: true, isDefinition: true)
!31 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 184, elements: !32)
!32 = !{!33}
!33 = !DISubrange(count: 23)
!34 = !DIGlobalVariableExpression(var: !35, expr: !DIExpression())
!35 = distinct !DIGlobalVariable(scope: null, file: !2, line: 263, type: !36, isLocal: true, isDefinition: true)
!36 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 264, elements: !37)
!37 = !{!38}
!38 = !DISubrange(count: 33)
!39 = !DIGlobalVariableExpression(var: !40, expr: !DIExpression())
!40 = distinct !DIGlobalVariable(scope: null, file: !2, line: 264, type: !41, isLocal: true, isDefinition: true)
!41 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 256, elements: !42)
!42 = !{!43}
!43 = !DISubrange(count: 32)
!44 = !DIGlobalVariableExpression(var: !45, expr: !DIExpression())
!45 = distinct !DIGlobalVariable(scope: null, file: !2, line: 265, type: !46, isLocal: true, isDefinition: true)
!46 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 272, elements: !47)
!47 = !{!48}
!48 = !DISubrange(count: 34)
!49 = !DIGlobalVariableExpression(var: !50, expr: !DIExpression())
!50 = distinct !DIGlobalVariable(scope: null, file: !2, line: 266, type: !36, isLocal: true, isDefinition: true)
!51 = !DIGlobalVariableExpression(var: !52, expr: !DIExpression())
!52 = distinct !DIGlobalVariable(scope: null, file: !2, line: 267, type: !53, isLocal: true, isDefinition: true)
!53 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 128, elements: !54)
!54 = !{!55}
!55 = !DISubrange(count: 16)
!56 = !DIGlobalVariableExpression(var: !57, expr: !DIExpression())
!57 = distinct !DIGlobalVariable(scope: null, file: !2, line: 268, type: !58, isLocal: true, isDefinition: true)
!58 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 384, elements: !59)
!59 = !{!60}
!60 = !DISubrange(count: 48)
!61 = !DIGlobalVariableExpression(var: !62, expr: !DIExpression())
!62 = distinct !DIGlobalVariable(scope: null, file: !2, line: 269, type: !63, isLocal: true, isDefinition: true)
!63 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 424, elements: !64)
!64 = !{!65}
!65 = !DISubrange(count: 53)
!66 = !DIGlobalVariableExpression(var: !67, expr: !DIExpression())
!67 = distinct !DIGlobalVariable(scope: null, file: !2, line: 281, type: !68, isLocal: true, isDefinition: true)
!68 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 48, elements: !69)
!69 = !{!70}
!70 = !DISubrange(count: 6)
!71 = !DIGlobalVariableExpression(var: !72, expr: !DIExpression())
!72 = distinct !DIGlobalVariable(scope: null, file: !2, line: 283, type: !73, isLocal: true, isDefinition: true)
!73 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 80, elements: !74)
!74 = !{!75}
!75 = !DISubrange(count: 10)
!76 = !DIGlobalVariableExpression(var: !77, expr: !DIExpression())
!77 = distinct !DIGlobalVariable(scope: null, file: !2, line: 287, type: !78, isLocal: true, isDefinition: true)
!78 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 40, elements: !79)
!79 = !{!80}
!80 = !DISubrange(count: 5)
!81 = !DIGlobalVariableExpression(var: !82, expr: !DIExpression())
!82 = distinct !DIGlobalVariable(scope: null, file: !2, line: 303, type: !83, isLocal: true, isDefinition: true)
!83 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 32, elements: !84)
!84 = !{!85}
!85 = !DISubrange(count: 4)
!86 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !87, globals: !100, splitDebugInlining: false, nameTableKind: None)
!87 = !{!88, !89}
!88 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!89 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !90, size: 64)
!90 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "list_int_element", file: !2, line: 19, size: 192, elements: !91)
!91 = !{!92, !98}
!92 = !DIDerivedType(tag: DW_TAG_member, name: "element", scope: !90, file: !2, line: 20, baseType: !93, size: 128)
!93 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "list_element", file: !2, line: 8, size: 128, elements: !94)
!94 = !{!95, !97}
!95 = !DIDerivedType(tag: DW_TAG_member, name: "prev", scope: !93, file: !2, line: 9, baseType: !96, size: 64)
!96 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !93, size: 64)
!97 = !DIDerivedType(tag: DW_TAG_member, name: "next", scope: !93, file: !2, line: 10, baseType: !96, size: 64, offset: 64)
!98 = !DIDerivedType(tag: DW_TAG_member, name: "value", scope: !90, file: !2, line: 21, baseType: !99, size: 32, offset: 128)
!99 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!100 = !{!0, !7, !9, !14, !19, !24, !29, !34, !39, !44, !49, !51, !56, !61, !66, !71, !76, !81}
!101 = !{i32 7, !"Dwarf Version", i32 5}
!102 = !{i32 2, !"Debug Info Version", i32 3}
!103 = !{i32 1, !"wchar_size", i32 4}
!104 = !{i32 8, !"PIC Level", i32 2}
!105 = !{i32 7, !"PIE Level", i32 2}
!106 = !{i32 7, !"uwtable", i32 2}
!107 = !{i32 7, !"frame-pointer", i32 2}
!108 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!109 = distinct !DISubprogram(name: "__list_callback", scope: !2, file: !2, line: 155, type: !110, scopeLine: 155, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!110 = !DISubroutineType(types: !111)
!111 = !{null, !112, !121}
!112 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !113, size: 64)
!113 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "list", file: !2, line: 13, size: 192, elements: !114)
!114 = !{!115, !116, !117}
!115 = !DIDerivedType(tag: DW_TAG_member, name: "front", scope: !113, file: !2, line: 14, baseType: !96, size: 64)
!116 = !DIDerivedType(tag: DW_TAG_member, name: "back", scope: !113, file: !2, line: 15, baseType: !96, size: 64, offset: 64)
!117 = !DIDerivedType(tag: DW_TAG_member, name: "size", scope: !113, file: !2, line: 16, baseType: !118, size: 64, offset: 128)
!118 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !119, line: 18, baseType: !120)
!119 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!120 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!121 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !122, size: 64)
!122 = !DISubroutineType(types: !123)
!123 = !{null, !96}
!124 = !{}
!125 = !DILocalVariable(name: "list", arg: 1, scope: !109, file: !2, line: 155, type: !112)
!126 = !DILocation(line: 155, column: 35, scope: !109)
!127 = !DILocalVariable(name: "fn", arg: 2, scope: !109, file: !2, line: 155, type: !121)
!128 = !DILocation(line: 155, column: 48, scope: !109)
!129 = !DILocalVariable(name: "drag", scope: !130, file: !2, line: 157, type: !96)
!130 = distinct !DILexicalBlock(scope: !109, file: !2, line: 157, column: 2)
!131 = !DILocation(line: 157, column: 28, scope: !130)
!132 = !DILocation(line: 157, column: 35, scope: !130)
!133 = !DILocation(line: 157, column: 41, scope: !130)
!134 = !DILocation(line: 157, column: 7, scope: !130)
!135 = !DILocation(line: 157, column: 48, scope: !136)
!136 = distinct !DILexicalBlock(scope: !130, file: !2, line: 157, column: 2)
!137 = !DILocation(line: 157, column: 53, scope: !136)
!138 = !DILocation(line: 157, column: 2, scope: !130)
!139 = !DILocation(line: 158, column: 3, scope: !140)
!140 = distinct !DILexicalBlock(scope: !136, file: !2, line: 157, column: 81)
!141 = !DILocation(line: 158, column: 6, scope: !140)
!142 = !DILocation(line: 159, column: 2, scope: !140)
!143 = !DILocation(line: 157, column: 69, scope: !136)
!144 = !DILocation(line: 157, column: 75, scope: !136)
!145 = !DILocation(line: 157, column: 67, scope: !136)
!146 = !DILocation(line: 157, column: 2, scope: !136)
!147 = distinct !{!147, !138, !148, !149}
!148 = !DILocation(line: 159, column: 2, scope: !130)
!149 = !{!"llvm.loop.mustprogress"}
!150 = !DILocation(line: 160, column: 1, scope: !109)
!151 = distinct !DISubprogram(name: "list_init", scope: !2, file: !2, line: 162, type: !152, scopeLine: 162, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!152 = !DISubroutineType(types: !153)
!153 = !{null, !112}
!154 = !DILocalVariable(name: "list", arg: 1, scope: !151, file: !2, line: 162, type: !112)
!155 = !DILocation(line: 162, column: 29, scope: !151)
!156 = !DILocation(line: 163, column: 2, scope: !151)
!157 = !DILocation(line: 163, column: 8, scope: !151)
!158 = !DILocation(line: 163, column: 14, scope: !151)
!159 = !DILocation(line: 164, column: 2, scope: !151)
!160 = !DILocation(line: 164, column: 8, scope: !151)
!161 = !DILocation(line: 164, column: 13, scope: !151)
!162 = !DILocation(line: 165, column: 2, scope: !151)
!163 = !DILocation(line: 165, column: 8, scope: !151)
!164 = !DILocation(line: 165, column: 13, scope: !151)
!165 = !DILocation(line: 166, column: 1, scope: !151)
!166 = distinct !DISubprogram(name: "list_empty", scope: !2, file: !2, line: 168, type: !167, scopeLine: 168, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!167 = !DISubroutineType(types: !168)
!168 = !{!169, !112}
!169 = !DIBasicType(name: "_Bool", size: 8, encoding: DW_ATE_boolean)
!170 = !DILocalVariable(name: "list", arg: 1, scope: !166, file: !2, line: 168, type: !112)
!171 = !DILocation(line: 168, column: 30, scope: !166)
!172 = !DILocation(line: 169, column: 9, scope: !166)
!173 = !DILocation(line: 169, column: 15, scope: !166)
!174 = !DILocation(line: 169, column: 20, scope: !166)
!175 = !DILocation(line: 169, column: 2, scope: !166)
!176 = distinct !DISubprogram(name: "list_size", scope: !2, file: !2, line: 172, type: !177, scopeLine: 172, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!177 = !DISubroutineType(types: !178)
!178 = !{!118, !112}
!179 = !DILocalVariable(name: "list", arg: 1, scope: !176, file: !2, line: 172, type: !112)
!180 = !DILocation(line: 172, column: 31, scope: !176)
!181 = !DILocation(line: 173, column: 9, scope: !176)
!182 = !DILocation(line: 173, column: 15, scope: !176)
!183 = !DILocation(line: 173, column: 2, scope: !176)
!184 = distinct !DISubprogram(name: "list_clear", scope: !2, file: !2, line: 176, type: !152, scopeLine: 176, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!185 = !DILocalVariable(name: "list", arg: 1, scope: !184, file: !2, line: 176, type: !112)
!186 = !DILocation(line: 176, column: 30, scope: !184)
!187 = !DILocalVariable(name: "size", scope: !184, file: !2, line: 177, type: !118)
!188 = !DILocation(line: 177, column: 9, scope: !184)
!189 = !DILocation(line: 177, column: 26, scope: !184)
!190 = !DILocation(line: 177, column: 16, scope: !184)
!191 = !DILocalVariable(name: "i", scope: !192, file: !2, line: 178, type: !118)
!192 = distinct !DILexicalBlock(scope: !184, file: !2, line: 178, column: 2)
!193 = !DILocation(line: 178, column: 14, scope: !192)
!194 = !DILocation(line: 178, column: 7, scope: !192)
!195 = !DILocation(line: 178, column: 21, scope: !196)
!196 = distinct !DILexicalBlock(scope: !192, file: !2, line: 178, column: 2)
!197 = !DILocation(line: 178, column: 25, scope: !196)
!198 = !DILocation(line: 178, column: 23, scope: !196)
!199 = !DILocation(line: 178, column: 2, scope: !192)
!200 = !DILocation(line: 179, column: 17, scope: !201)
!201 = distinct !DILexicalBlock(scope: !196, file: !2, line: 178, column: 36)
!202 = !DILocation(line: 179, column: 36, scope: !201)
!203 = !DILocation(line: 179, column: 23, scope: !201)
!204 = !DILocation(line: 179, column: 3, scope: !201)
!205 = !DILocation(line: 180, column: 2, scope: !201)
!206 = !DILocation(line: 178, column: 32, scope: !196)
!207 = !DILocation(line: 178, column: 2, scope: !196)
!208 = distinct !{!208, !199, !209, !149}
!209 = !DILocation(line: 180, column: 2, scope: !192)
!210 = !DILocation(line: 181, column: 1, scope: !184)
!211 = distinct !DISubprogram(name: "__list_remove", scope: !2, file: !2, line: 123, type: !212, scopeLine: 123, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !86, retainedNodes: !124)
!212 = !DISubroutineType(types: !213)
!213 = !{!96, !112, !96}
!214 = !DILocalVariable(name: "list", arg: 1, scope: !211, file: !2, line: 123, type: !112)
!215 = !DILocation(line: 123, column: 56, scope: !211)
!216 = !DILocalVariable(name: "element", arg: 2, scope: !211, file: !2, line: 123, type: !96)
!217 = !DILocation(line: 123, column: 83, scope: !211)
!218 = !DILocation(line: 125, column: 2, scope: !211)
!219 = !DILocation(line: 125, column: 8, scope: !211)
!220 = !DILocation(line: 125, column: 12, scope: !211)
!221 = !DILocalVariable(name: "prev", scope: !211, file: !2, line: 127, type: !96)
!222 = !DILocation(line: 127, column: 23, scope: !211)
!223 = !DILocation(line: 127, column: 30, scope: !211)
!224 = !DILocation(line: 127, column: 39, scope: !211)
!225 = !DILocalVariable(name: "next", scope: !211, file: !2, line: 128, type: !96)
!226 = !DILocation(line: 128, column: 23, scope: !211)
!227 = !DILocation(line: 128, column: 30, scope: !211)
!228 = !DILocation(line: 128, column: 39, scope: !211)
!229 = !DILocation(line: 131, column: 6, scope: !230)
!230 = distinct !DILexicalBlock(scope: !211, file: !2, line: 131, column: 6)
!231 = !DILocation(line: 131, column: 11, scope: !230)
!232 = !DILocation(line: 131, column: 6, scope: !211)
!233 = !DILocation(line: 132, column: 16, scope: !234)
!234 = distinct !DILexicalBlock(scope: !230, file: !2, line: 131, column: 20)
!235 = !DILocation(line: 132, column: 3, scope: !234)
!236 = !DILocation(line: 132, column: 9, scope: !234)
!237 = !DILocation(line: 132, column: 14, scope: !234)
!238 = !DILocation(line: 135, column: 2, scope: !234)
!239 = !DILocation(line: 136, column: 16, scope: !240)
!240 = distinct !DILexicalBlock(scope: !230, file: !2, line: 135, column: 9)
!241 = !DILocation(line: 136, column: 3, scope: !240)
!242 = !DILocation(line: 136, column: 9, scope: !240)
!243 = !DILocation(line: 136, column: 14, scope: !240)
!244 = !DILocation(line: 140, column: 6, scope: !245)
!245 = distinct !DILexicalBlock(scope: !211, file: !2, line: 140, column: 6)
!246 = !DILocation(line: 140, column: 11, scope: !245)
!247 = !DILocation(line: 140, column: 6, scope: !211)
!248 = !DILocation(line: 141, column: 16, scope: !249)
!249 = distinct !DILexicalBlock(scope: !245, file: !2, line: 140, column: 20)
!250 = !DILocation(line: 141, column: 3, scope: !249)
!251 = !DILocation(line: 141, column: 9, scope: !249)
!252 = !DILocation(line: 141, column: 14, scope: !249)
!253 = !DILocation(line: 144, column: 2, scope: !249)
!254 = !DILocation(line: 145, column: 17, scope: !255)
!255 = distinct !DILexicalBlock(scope: !245, file: !2, line: 144, column: 9)
!256 = !DILocation(line: 145, column: 3, scope: !255)
!257 = !DILocation(line: 145, column: 9, scope: !255)
!258 = !DILocation(line: 145, column: 15, scope: !255)
!259 = !DILocation(line: 149, column: 2, scope: !211)
!260 = !DILocation(line: 149, column: 11, scope: !211)
!261 = !DILocation(line: 149, column: 16, scope: !211)
!262 = !DILocation(line: 150, column: 2, scope: !211)
!263 = !DILocation(line: 150, column: 11, scope: !211)
!264 = !DILocation(line: 150, column: 16, scope: !211)
!265 = !DILocation(line: 152, column: 9, scope: !211)
!266 = !DILocation(line: 152, column: 2, scope: !211)
!267 = distinct !DISubprogram(name: "__list_front", scope: !2, file: !2, line: 24, type: !268, scopeLine: 24, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !86, retainedNodes: !124)
!268 = !DISubroutineType(types: !269)
!269 = !{!96, !112}
!270 = !DILocalVariable(name: "list", arg: 1, scope: !267, file: !2, line: 24, type: !112)
!271 = !DILocation(line: 24, column: 55, scope: !267)
!272 = !DILocation(line: 25, column: 9, scope: !267)
!273 = !DILocation(line: 25, column: 15, scope: !267)
!274 = !DILocation(line: 25, column: 2, scope: !267)
!275 = distinct !DISubprogram(name: "list_int_front", scope: !2, file: !2, line: 183, type: !276, scopeLine: 183, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!276 = !DISubroutineType(types: !277)
!277 = !{!278, !112}
!278 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !99, size: 64)
!279 = !DILocalVariable(name: "list", arg: 1, scope: !275, file: !2, line: 183, type: !112)
!280 = !DILocation(line: 183, column: 34, scope: !275)
!281 = !DILocalVariable(name: "front", scope: !275, file: !2, line: 184, type: !96)
!282 = !DILocation(line: 184, column: 23, scope: !275)
!283 = !DILocation(line: 184, column: 44, scope: !275)
!284 = !DILocation(line: 184, column: 31, scope: !275)
!285 = !DILocation(line: 185, column: 6, scope: !286)
!286 = distinct !DILexicalBlock(scope: !275, file: !2, line: 185, column: 6)
!287 = !DILocation(line: 185, column: 12, scope: !286)
!288 = !DILocation(line: 185, column: 6, scope: !275)
!289 = !DILocation(line: 186, column: 3, scope: !290)
!290 = distinct !DILexicalBlock(scope: !286, file: !2, line: 185, column: 21)
!291 = !DILocation(line: 189, column: 39, scope: !275)
!292 = !DILocation(line: 189, column: 47, scope: !275)
!293 = !DILocation(line: 189, column: 2, scope: !275)
!294 = !DILocation(line: 190, column: 1, scope: !275)
!295 = distinct !DISubprogram(name: "list_int_back", scope: !2, file: !2, line: 192, type: !276, scopeLine: 192, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!296 = !DILocalVariable(name: "list", arg: 1, scope: !295, file: !2, line: 192, type: !112)
!297 = !DILocation(line: 192, column: 33, scope: !295)
!298 = !DILocalVariable(name: "back", scope: !295, file: !2, line: 193, type: !96)
!299 = !DILocation(line: 193, column: 23, scope: !295)
!300 = !DILocation(line: 193, column: 42, scope: !295)
!301 = !DILocation(line: 193, column: 30, scope: !295)
!302 = !DILocation(line: 194, column: 6, scope: !303)
!303 = distinct !DILexicalBlock(scope: !295, file: !2, line: 194, column: 6)
!304 = !DILocation(line: 194, column: 11, scope: !303)
!305 = !DILocation(line: 194, column: 6, scope: !295)
!306 = !DILocation(line: 195, column: 3, scope: !307)
!307 = distinct !DILexicalBlock(scope: !303, file: !2, line: 194, column: 20)
!308 = !DILocation(line: 198, column: 39, scope: !295)
!309 = !DILocation(line: 198, column: 46, scope: !295)
!310 = !DILocation(line: 198, column: 2, scope: !295)
!311 = !DILocation(line: 199, column: 1, scope: !295)
!312 = distinct !DISubprogram(name: "__list_back", scope: !2, file: !2, line: 28, type: !268, scopeLine: 28, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !86, retainedNodes: !124)
!313 = !DILocalVariable(name: "list", arg: 1, scope: !312, file: !2, line: 28, type: !112)
!314 = !DILocation(line: 28, column: 54, scope: !312)
!315 = !DILocation(line: 29, column: 9, scope: !312)
!316 = !DILocation(line: 29, column: 15, scope: !312)
!317 = !DILocation(line: 29, column: 2, scope: !312)
!318 = distinct !DISubprogram(name: "list_int_push_front", scope: !2, file: !2, line: 201, type: !319, scopeLine: 201, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!319 = !DISubroutineType(types: !320)
!320 = !{!99, !112, !99}
!321 = !DILocalVariable(name: "list", arg: 1, scope: !318, file: !2, line: 201, type: !112)
!322 = !DILocation(line: 201, column: 38, scope: !318)
!323 = !DILocalVariable(name: "value", arg: 2, scope: !318, file: !2, line: 201, type: !99)
!324 = !DILocation(line: 201, column: 48, scope: !318)
!325 = !DILocalVariable(name: "element", scope: !318, file: !2, line: 202, type: !89)
!326 = !DILocation(line: 202, column: 27, scope: !318)
!327 = !DILocation(line: 202, column: 65, scope: !318)
!328 = !DILocation(line: 203, column: 6, scope: !329)
!329 = distinct !DILexicalBlock(scope: !318, file: !2, line: 203, column: 6)
!330 = !DILocation(line: 203, column: 14, scope: !329)
!331 = !DILocation(line: 203, column: 6, scope: !318)
!332 = !DILocation(line: 204, column: 3, scope: !333)
!333 = distinct !DILexicalBlock(scope: !329, file: !2, line: 203, column: 23)
!334 = !DILocation(line: 206, column: 19, scope: !318)
!335 = !DILocation(line: 206, column: 2, scope: !318)
!336 = !DILocation(line: 206, column: 11, scope: !318)
!337 = !DILocation(line: 206, column: 17, scope: !318)
!338 = !DILocation(line: 208, column: 20, scope: !318)
!339 = !DILocation(line: 208, column: 27, scope: !318)
!340 = !DILocation(line: 208, column: 36, scope: !318)
!341 = !DILocation(line: 208, column: 2, scope: !318)
!342 = !DILocation(line: 209, column: 2, scope: !318)
!343 = !DILocation(line: 210, column: 1, scope: !318)
!344 = distinct !DISubprogram(name: "__list_push_front", scope: !2, file: !2, line: 51, type: !345, scopeLine: 51, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !86, retainedNodes: !124)
!345 = !DISubroutineType(types: !346)
!346 = !{null, !112, !96}
!347 = !DILocalVariable(name: "list", arg: 1, scope: !344, file: !2, line: 51, type: !112)
!348 = !DILocation(line: 51, column: 44, scope: !344)
!349 = !DILocalVariable(name: "element", arg: 2, scope: !344, file: !2, line: 51, type: !96)
!350 = !DILocation(line: 51, column: 71, scope: !344)
!351 = !DILocation(line: 53, column: 2, scope: !344)
!352 = !DILocation(line: 53, column: 8, scope: !344)
!353 = !DILocation(line: 53, column: 12, scope: !344)
!354 = !DILocation(line: 55, column: 2, scope: !344)
!355 = !DILocation(line: 55, column: 11, scope: !344)
!356 = !DILocation(line: 55, column: 16, scope: !344)
!357 = !DILocation(line: 56, column: 18, scope: !344)
!358 = !DILocation(line: 56, column: 24, scope: !344)
!359 = !DILocation(line: 56, column: 2, scope: !344)
!360 = !DILocation(line: 56, column: 11, scope: !344)
!361 = !DILocation(line: 56, column: 16, scope: !344)
!362 = !DILocation(line: 59, column: 6, scope: !363)
!363 = distinct !DILexicalBlock(scope: !344, file: !2, line: 59, column: 6)
!364 = !DILocation(line: 59, column: 12, scope: !363)
!365 = !DILocation(line: 59, column: 18, scope: !363)
!366 = !DILocation(line: 59, column: 6, scope: !344)
!367 = !DILocation(line: 60, column: 23, scope: !368)
!368 = distinct !DILexicalBlock(scope: !363, file: !2, line: 59, column: 27)
!369 = !DILocation(line: 60, column: 3, scope: !368)
!370 = !DILocation(line: 60, column: 9, scope: !368)
!371 = !DILocation(line: 60, column: 16, scope: !368)
!372 = !DILocation(line: 60, column: 21, scope: !368)
!373 = !DILocation(line: 63, column: 2, scope: !368)
!374 = !DILocation(line: 64, column: 16, scope: !375)
!375 = distinct !DILexicalBlock(scope: !363, file: !2, line: 63, column: 9)
!376 = !DILocation(line: 64, column: 3, scope: !375)
!377 = !DILocation(line: 64, column: 9, scope: !375)
!378 = !DILocation(line: 64, column: 14, scope: !375)
!379 = !DILocation(line: 67, column: 16, scope: !344)
!380 = !DILocation(line: 67, column: 2, scope: !344)
!381 = !DILocation(line: 67, column: 8, scope: !344)
!382 = !DILocation(line: 67, column: 14, scope: !344)
!383 = !DILocation(line: 68, column: 1, scope: !344)
!384 = distinct !DISubprogram(name: "list_int_push_back", scope: !2, file: !2, line: 212, type: !319, scopeLine: 212, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!385 = !DILocalVariable(name: "list", arg: 1, scope: !384, file: !2, line: 212, type: !112)
!386 = !DILocation(line: 212, column: 37, scope: !384)
!387 = !DILocalVariable(name: "value", arg: 2, scope: !384, file: !2, line: 212, type: !99)
!388 = !DILocation(line: 212, column: 47, scope: !384)
!389 = !DILocalVariable(name: "element", scope: !384, file: !2, line: 213, type: !89)
!390 = !DILocation(line: 213, column: 27, scope: !384)
!391 = !DILocation(line: 213, column: 65, scope: !384)
!392 = !DILocation(line: 214, column: 6, scope: !393)
!393 = distinct !DILexicalBlock(scope: !384, file: !2, line: 214, column: 6)
!394 = !DILocation(line: 214, column: 14, scope: !393)
!395 = !DILocation(line: 214, column: 6, scope: !384)
!396 = !DILocation(line: 215, column: 3, scope: !397)
!397 = distinct !DILexicalBlock(scope: !393, file: !2, line: 214, column: 23)
!398 = !DILocation(line: 217, column: 19, scope: !384)
!399 = !DILocation(line: 217, column: 2, scope: !384)
!400 = !DILocation(line: 217, column: 11, scope: !384)
!401 = !DILocation(line: 217, column: 17, scope: !384)
!402 = !DILocation(line: 219, column: 19, scope: !384)
!403 = !DILocation(line: 219, column: 26, scope: !384)
!404 = !DILocation(line: 219, column: 35, scope: !384)
!405 = !DILocation(line: 219, column: 2, scope: !384)
!406 = !DILocation(line: 220, column: 2, scope: !384)
!407 = !DILocation(line: 221, column: 1, scope: !384)
!408 = distinct !DISubprogram(name: "__list_push_back", scope: !2, file: !2, line: 32, type: !345, scopeLine: 32, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !86, retainedNodes: !124)
!409 = !DILocalVariable(name: "list", arg: 1, scope: !408, file: !2, line: 32, type: !112)
!410 = !DILocation(line: 32, column: 43, scope: !408)
!411 = !DILocalVariable(name: "element", arg: 2, scope: !408, file: !2, line: 32, type: !96)
!412 = !DILocation(line: 32, column: 70, scope: !408)
!413 = !DILocation(line: 34, column: 2, scope: !408)
!414 = !DILocation(line: 34, column: 8, scope: !408)
!415 = !DILocation(line: 34, column: 12, scope: !408)
!416 = !DILocation(line: 36, column: 2, scope: !408)
!417 = !DILocation(line: 36, column: 11, scope: !408)
!418 = !DILocation(line: 36, column: 16, scope: !408)
!419 = !DILocation(line: 37, column: 18, scope: !408)
!420 = !DILocation(line: 37, column: 24, scope: !408)
!421 = !DILocation(line: 37, column: 2, scope: !408)
!422 = !DILocation(line: 37, column: 11, scope: !408)
!423 = !DILocation(line: 37, column: 16, scope: !408)
!424 = !DILocation(line: 40, column: 6, scope: !425)
!425 = distinct !DILexicalBlock(scope: !408, file: !2, line: 40, column: 6)
!426 = !DILocation(line: 40, column: 12, scope: !425)
!427 = !DILocation(line: 40, column: 17, scope: !425)
!428 = !DILocation(line: 40, column: 6, scope: !408)
!429 = !DILocation(line: 41, column: 22, scope: !430)
!430 = distinct !DILexicalBlock(scope: !425, file: !2, line: 40, column: 26)
!431 = !DILocation(line: 41, column: 3, scope: !430)
!432 = !DILocation(line: 41, column: 9, scope: !430)
!433 = !DILocation(line: 41, column: 15, scope: !430)
!434 = !DILocation(line: 41, column: 20, scope: !430)
!435 = !DILocation(line: 44, column: 2, scope: !430)
!436 = !DILocation(line: 45, column: 17, scope: !437)
!437 = distinct !DILexicalBlock(scope: !425, file: !2, line: 44, column: 9)
!438 = !DILocation(line: 45, column: 3, scope: !437)
!439 = !DILocation(line: 45, column: 9, scope: !437)
!440 = !DILocation(line: 45, column: 15, scope: !437)
!441 = !DILocation(line: 48, column: 15, scope: !408)
!442 = !DILocation(line: 48, column: 2, scope: !408)
!443 = !DILocation(line: 48, column: 8, scope: !408)
!444 = !DILocation(line: 48, column: 13, scope: !408)
!445 = !DILocation(line: 49, column: 1, scope: !408)
!446 = distinct !DISubprogram(name: "list_int_get", scope: !2, file: !2, line: 223, type: !447, scopeLine: 223, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!447 = !DISubroutineType(types: !448)
!448 = !{!278, !112, !118}
!449 = !DILocalVariable(name: "list", arg: 1, scope: !446, file: !2, line: 223, type: !112)
!450 = !DILocation(line: 223, column: 32, scope: !446)
!451 = !DILocalVariable(name: "position", arg: 2, scope: !446, file: !2, line: 223, type: !118)
!452 = !DILocation(line: 223, column: 45, scope: !446)
!453 = !DILocalVariable(name: "element", scope: !446, file: !2, line: 224, type: !96)
!454 = !DILocation(line: 224, column: 23, scope: !446)
!455 = !DILocation(line: 224, column: 44, scope: !446)
!456 = !DILocation(line: 224, column: 50, scope: !446)
!457 = !DILocation(line: 224, column: 33, scope: !446)
!458 = !DILocation(line: 225, column: 6, scope: !459)
!459 = distinct !DILexicalBlock(scope: !446, file: !2, line: 225, column: 6)
!460 = !DILocation(line: 225, column: 14, scope: !459)
!461 = !DILocation(line: 225, column: 6, scope: !446)
!462 = !DILocation(line: 226, column: 41, scope: !463)
!463 = distinct !DILexicalBlock(scope: !459, file: !2, line: 225, column: 23)
!464 = !DILocation(line: 226, column: 51, scope: !463)
!465 = !DILocation(line: 226, column: 3, scope: !463)
!466 = !DILocation(line: 228, column: 2, scope: !446)
!467 = !DILocation(line: 229, column: 1, scope: !446)
!468 = distinct !DISubprogram(name: "__list_get", scope: !2, file: !2, line: 108, type: !469, scopeLine: 108, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !86, retainedNodes: !124)
!469 = !DISubroutineType(types: !470)
!470 = !{!96, !112, !118}
!471 = !DILocalVariable(name: "list", arg: 1, scope: !468, file: !2, line: 108, type: !112)
!472 = !DILocation(line: 108, column: 53, scope: !468)
!473 = !DILocalVariable(name: "position", arg: 2, scope: !468, file: !2, line: 108, type: !118)
!474 = !DILocation(line: 108, column: 66, scope: !468)
!475 = !DILocation(line: 110, column: 6, scope: !476)
!476 = distinct !DILexicalBlock(scope: !468, file: !2, line: 110, column: 6)
!477 = !DILocation(line: 110, column: 18, scope: !476)
!478 = !DILocation(line: 110, column: 24, scope: !476)
!479 = !DILocation(line: 110, column: 15, scope: !476)
!480 = !DILocation(line: 110, column: 6, scope: !468)
!481 = !DILocation(line: 111, column: 3, scope: !482)
!482 = distinct !DILexicalBlock(scope: !476, file: !2, line: 110, column: 30)
!483 = !DILocalVariable(name: "drag", scope: !468, file: !2, line: 115, type: !96)
!484 = !DILocation(line: 115, column: 23, scope: !468)
!485 = !DILocation(line: 115, column: 30, scope: !468)
!486 = !DILocation(line: 115, column: 36, scope: !468)
!487 = !DILocalVariable(name: "i", scope: !488, file: !2, line: 116, type: !118)
!488 = distinct !DILexicalBlock(scope: !468, file: !2, line: 116, column: 2)
!489 = !DILocation(line: 116, column: 14, scope: !488)
!490 = !DILocation(line: 116, column: 7, scope: !488)
!491 = !DILocation(line: 116, column: 21, scope: !492)
!492 = distinct !DILexicalBlock(scope: !488, file: !2, line: 116, column: 2)
!493 = !DILocation(line: 116, column: 25, scope: !492)
!494 = !DILocation(line: 116, column: 23, scope: !492)
!495 = !DILocation(line: 116, column: 2, scope: !488)
!496 = !DILocation(line: 117, column: 10, scope: !497)
!497 = distinct !DILexicalBlock(scope: !492, file: !2, line: 116, column: 40)
!498 = !DILocation(line: 117, column: 16, scope: !497)
!499 = !DILocation(line: 117, column: 8, scope: !497)
!500 = !DILocation(line: 118, column: 2, scope: !497)
!501 = !DILocation(line: 116, column: 36, scope: !492)
!502 = !DILocation(line: 116, column: 2, scope: !492)
!503 = distinct !{!503, !495, !504, !149}
!504 = !DILocation(line: 118, column: 2, scope: !488)
!505 = !DILocation(line: 120, column: 9, scope: !468)
!506 = !DILocation(line: 120, column: 2, scope: !468)
!507 = !DILocation(line: 121, column: 1, scope: !468)
!508 = distinct !DISubprogram(name: "list_int_remove", scope: !2, file: !2, line: 231, type: !509, scopeLine: 231, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!509 = !DISubroutineType(types: !510)
!510 = !{!99, !112, !118}
!511 = !DILocalVariable(name: "list", arg: 1, scope: !508, file: !2, line: 231, type: !112)
!512 = !DILocation(line: 231, column: 34, scope: !508)
!513 = !DILocalVariable(name: "position", arg: 2, scope: !508, file: !2, line: 231, type: !118)
!514 = !DILocation(line: 231, column: 47, scope: !508)
!515 = !DILocalVariable(name: "element", scope: !508, file: !2, line: 232, type: !96)
!516 = !DILocation(line: 232, column: 23, scope: !508)
!517 = !DILocation(line: 232, column: 44, scope: !508)
!518 = !DILocation(line: 232, column: 50, scope: !508)
!519 = !DILocation(line: 232, column: 33, scope: !508)
!520 = !DILocation(line: 233, column: 6, scope: !521)
!521 = distinct !DILexicalBlock(scope: !508, file: !2, line: 233, column: 6)
!522 = !DILocation(line: 233, column: 6, scope: !508)
!523 = !DILocation(line: 234, column: 17, scope: !524)
!524 = distinct !DILexicalBlock(scope: !521, file: !2, line: 233, column: 15)
!525 = !DILocation(line: 234, column: 23, scope: !524)
!526 = !DILocation(line: 234, column: 3, scope: !524)
!527 = !DILocation(line: 235, column: 8, scope: !524)
!528 = !DILocation(line: 235, column: 3, scope: !524)
!529 = !DILocation(line: 236, column: 3, scope: !524)
!530 = !DILocation(line: 239, column: 2, scope: !508)
!531 = !DILocation(line: 240, column: 1, scope: !508)
!532 = distinct !DISubprogram(name: "__list_int_print_helper", scope: !2, file: !2, line: 242, type: !122, scopeLine: 242, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!533 = !DILocalVariable(name: "element", arg: 1, scope: !532, file: !2, line: 242, type: !96)
!534 = !DILocation(line: 242, column: 51, scope: !532)
!535 = !DILocalVariable(name: "int_element", scope: !532, file: !2, line: 243, type: !89)
!536 = !DILocation(line: 243, column: 27, scope: !532)
!537 = !DILocation(line: 243, column: 69, scope: !532)
!538 = !DILocation(line: 244, column: 15, scope: !532)
!539 = !DILocation(line: 244, column: 28, scope: !532)
!540 = !DILocation(line: 244, column: 2, scope: !532)
!541 = !DILocation(line: 245, column: 6, scope: !542)
!542 = distinct !DILexicalBlock(scope: !532, file: !2, line: 245, column: 6)
!543 = !DILocation(line: 245, column: 19, scope: !542)
!544 = !DILocation(line: 245, column: 27, scope: !542)
!545 = !DILocation(line: 245, column: 6, scope: !532)
!546 = !DILocation(line: 246, column: 3, scope: !547)
!547 = distinct !DILexicalBlock(scope: !542, file: !2, line: 245, column: 33)
!548 = !DILocation(line: 247, column: 2, scope: !547)
!549 = !DILocation(line: 248, column: 3, scope: !550)
!550 = distinct !DILexicalBlock(scope: !542, file: !2, line: 247, column: 9)
!551 = !DILocation(line: 250, column: 1, scope: !532)
!552 = distinct !DISubprogram(name: "list_int_print", scope: !2, file: !2, line: 252, type: !152, scopeLine: 252, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!553 = !DILocalVariable(name: "list", arg: 1, scope: !552, file: !2, line: 252, type: !112)
!554 = !DILocation(line: 252, column: 34, scope: !552)
!555 = !DILocation(line: 253, column: 18, scope: !552)
!556 = !DILocation(line: 253, column: 2, scope: !552)
!557 = !DILocation(line: 254, column: 1, scope: !552)
!558 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 256, type: !559, scopeLine: 257, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !86, retainedNodes: !124)
!559 = !DISubroutineType(types: !560)
!560 = !{!99, !99, !561}
!561 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !562, size: 64)
!562 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!563 = !DILocalVariable(name: "argc", arg: 1, scope: !558, file: !2, line: 256, type: !99)
!564 = !DILocation(line: 256, column: 14, scope: !558)
!565 = !DILocalVariable(name: "argv", arg: 2, scope: !558, file: !2, line: 256, type: !561)
!566 = !DILocation(line: 256, column: 26, scope: !558)
!567 = !DILocation(line: 258, column: 6, scope: !568)
!568 = distinct !DILexicalBlock(scope: !558, file: !2, line: 258, column: 6)
!569 = !DILocation(line: 258, column: 11, scope: !568)
!570 = !DILocation(line: 258, column: 16, scope: !568)
!571 = !DILocation(line: 258, column: 26, scope: !568)
!572 = !DILocation(line: 258, column: 19, scope: !568)
!573 = !DILocation(line: 258, column: 41, scope: !568)
!574 = !DILocation(line: 258, column: 46, scope: !568)
!575 = !DILocation(line: 258, column: 56, scope: !568)
!576 = !DILocation(line: 258, column: 49, scope: !568)
!577 = !DILocation(line: 258, column: 75, scope: !568)
!578 = !DILocation(line: 258, column: 6, scope: !558)
!579 = !DILocation(line: 259, column: 33, scope: !580)
!580 = distinct !DILexicalBlock(scope: !568, file: !2, line: 258, column: 81)
!581 = !DILocation(line: 259, column: 42, scope: !580)
!582 = !DILocation(line: 259, column: 3, scope: !580)
!583 = !DILocation(line: 260, column: 3, scope: !580)
!584 = !DILocation(line: 261, column: 3, scope: !580)
!585 = !DILocation(line: 262, column: 3, scope: !580)
!586 = !DILocation(line: 263, column: 3, scope: !580)
!587 = !DILocation(line: 264, column: 3, scope: !580)
!588 = !DILocation(line: 265, column: 3, scope: !580)
!589 = !DILocation(line: 266, column: 3, scope: !580)
!590 = !DILocation(line: 267, column: 3, scope: !580)
!591 = !DILocation(line: 268, column: 3, scope: !580)
!592 = !DILocation(line: 269, column: 3, scope: !580)
!593 = !DILocation(line: 270, column: 3, scope: !580)
!594 = !DILocalVariable(name: "list", scope: !558, file: !2, line: 274, type: !113)
!595 = !DILocation(line: 274, column: 14, scope: !558)
!596 = !DILocation(line: 275, column: 2, scope: !558)
!597 = !DILocalVariable(name: "i", scope: !598, file: !2, line: 277, type: !99)
!598 = distinct !DILexicalBlock(scope: !558, file: !2, line: 277, column: 2)
!599 = !DILocation(line: 277, column: 11, scope: !598)
!600 = !DILocation(line: 277, column: 7, scope: !598)
!601 = !DILocation(line: 277, column: 18, scope: !602)
!602 = distinct !DILexicalBlock(scope: !598, file: !2, line: 277, column: 2)
!603 = !DILocation(line: 277, column: 22, scope: !602)
!604 = !DILocation(line: 277, column: 20, scope: !602)
!605 = !DILocation(line: 277, column: 2, scope: !598)
!606 = !DILocation(line: 278, column: 11, scope: !607)
!607 = distinct !DILexicalBlock(scope: !602, file: !2, line: 277, column: 33)
!608 = !DILocation(line: 278, column: 16, scope: !607)
!609 = !DILocation(line: 278, column: 3, scope: !607)
!610 = !DILocation(line: 280, column: 9, scope: !611)
!611 = distinct !DILexicalBlock(scope: !612, file: !2, line: 280, column: 9)
!612 = distinct !DILexicalBlock(scope: !607, file: !2, line: 278, column: 23)
!613 = !DILocation(line: 280, column: 9, scope: !612)
!614 = !DILocation(line: 281, column: 6, scope: !615)
!615 = distinct !DILexicalBlock(scope: !611, file: !2, line: 280, column: 28)
!616 = !DILocation(line: 282, column: 5, scope: !615)
!617 = !DILocation(line: 283, column: 6, scope: !618)
!618 = distinct !DILexicalBlock(scope: !611, file: !2, line: 282, column: 12)
!619 = !DILocation(line: 285, column: 5, scope: !612)
!620 = !DILocation(line: 287, column: 21, scope: !612)
!621 = !DILocation(line: 287, column: 5, scope: !612)
!622 = !DILocation(line: 288, column: 5, scope: !612)
!623 = !DILocation(line: 290, column: 42, scope: !624)
!624 = distinct !DILexicalBlock(scope: !612, file: !2, line: 290, column: 9)
!625 = !DILocation(line: 290, column: 47, scope: !624)
!626 = !DILocation(line: 290, column: 36, scope: !624)
!627 = !DILocation(line: 290, column: 9, scope: !624)
!628 = !DILocation(line: 290, column: 55, scope: !624)
!629 = !DILocation(line: 290, column: 9, scope: !612)
!630 = !DILocation(line: 291, column: 6, scope: !631)
!631 = distinct !DILexicalBlock(scope: !624, file: !2, line: 290, column: 61)
!632 = !DILocation(line: 293, column: 5, scope: !612)
!633 = !DILocation(line: 295, column: 41, scope: !634)
!634 = distinct !DILexicalBlock(scope: !612, file: !2, line: 295, column: 9)
!635 = !DILocation(line: 295, column: 46, scope: !634)
!636 = !DILocation(line: 295, column: 35, scope: !634)
!637 = !DILocation(line: 295, column: 9, scope: !634)
!638 = !DILocation(line: 295, column: 54, scope: !634)
!639 = !DILocation(line: 295, column: 9, scope: !612)
!640 = !DILocation(line: 296, column: 6, scope: !641)
!641 = distinct !DILexicalBlock(scope: !634, file: !2, line: 295, column: 60)
!642 = !DILocation(line: 298, column: 5, scope: !612)
!643 = !DILocalVariable(name: "front", scope: !644, file: !2, line: 301, type: !278)
!644 = distinct !DILexicalBlock(scope: !612, file: !2, line: 300, column: 5)
!645 = !DILocation(line: 301, column: 11, scope: !644)
!646 = !DILocation(line: 301, column: 19, scope: !644)
!647 = !DILocation(line: 302, column: 10, scope: !648)
!648 = distinct !DILexicalBlock(scope: !644, file: !2, line: 302, column: 10)
!649 = !DILocation(line: 302, column: 16, scope: !648)
!650 = !DILocation(line: 302, column: 10, scope: !644)
!651 = !DILocation(line: 303, column: 23, scope: !652)
!652 = distinct !DILexicalBlock(scope: !648, file: !2, line: 302, column: 25)
!653 = !DILocation(line: 303, column: 22, scope: !652)
!654 = !DILocation(line: 303, column: 7, scope: !652)
!655 = !DILocation(line: 304, column: 6, scope: !652)
!656 = !DILocation(line: 306, column: 5, scope: !612)
!657 = !DILocalVariable(name: "front", scope: !658, file: !2, line: 309, type: !278)
!658 = distinct !DILexicalBlock(scope: !612, file: !2, line: 308, column: 5)
!659 = !DILocation(line: 309, column: 11, scope: !658)
!660 = !DILocation(line: 309, column: 19, scope: !658)
!661 = !DILocation(line: 310, column: 10, scope: !662)
!662 = distinct !DILexicalBlock(scope: !658, file: !2, line: 310, column: 10)
!663 = !DILocation(line: 310, column: 16, scope: !662)
!664 = !DILocation(line: 310, column: 10, scope: !658)
!665 = !DILocation(line: 311, column: 23, scope: !666)
!666 = distinct !DILexicalBlock(scope: !662, file: !2, line: 310, column: 25)
!667 = !DILocation(line: 311, column: 22, scope: !666)
!668 = !DILocation(line: 311, column: 7, scope: !666)
!669 = !DILocation(line: 312, column: 6, scope: !666)
!670 = !DILocation(line: 314, column: 5, scope: !612)
!671 = !DILocation(line: 316, column: 5, scope: !612)
!672 = !DILocation(line: 317, column: 5, scope: !612)
!673 = !DILocation(line: 319, column: 34, scope: !612)
!674 = !DILocation(line: 319, column: 39, scope: !612)
!675 = !DILocation(line: 319, column: 28, scope: !612)
!676 = !DILocation(line: 319, column: 5, scope: !612)
!677 = !DILocation(line: 320, column: 5, scope: !612)
!678 = !DILocation(line: 322, column: 5, scope: !612)
!679 = !DILocation(line: 323, column: 5, scope: !612)
!680 = !DILocation(line: 326, column: 5, scope: !612)
!681 = !DILocation(line: 328, column: 2, scope: !607)
!682 = !DILocation(line: 277, column: 29, scope: !602)
!683 = !DILocation(line: 277, column: 2, scope: !602)
!684 = distinct !{!684, !605, !685, !149}
!685 = !DILocation(line: 328, column: 2, scope: !598)
!686 = !DILocation(line: 330, column: 2, scope: !558)
!687 = !DILocation(line: 331, column: 1, scope: !558)
