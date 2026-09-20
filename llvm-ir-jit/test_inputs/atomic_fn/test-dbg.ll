; ModuleID = 'atomic_fn/test.c'
source_filename = "atomic_fn/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@var = dso_local global i32 1, align 4, !dbg !0
@.str = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @increment(i32 noundef %0) #0 !dbg !22 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  call void @llvm.dbg.declare(metadata ptr %2, metadata !26, metadata !DIExpression()), !dbg !27
  %3 = load i32, ptr %2, align 4, !dbg !28
  %4 = add nsw i32 %3, 1, !dbg !29
  ret i32 %4, !dbg !30
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @atomic_fn(ptr noundef %0, ptr noundef %1) #0 !dbg !31 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i8, align 1
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i8, align 1
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !36, metadata !DIExpression()), !dbg !37
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !38, metadata !DIExpression()), !dbg !39
  call void @llvm.dbg.declare(metadata ptr %5, metadata !40, metadata !DIExpression()), !dbg !42
  store i8 0, ptr %5, align 1, !dbg !42
  br label %11, !dbg !43

11:                                               ; preds = %31, %2
  call void @llvm.dbg.declare(metadata ptr %6, metadata !44, metadata !DIExpression()), !dbg !46
  %12 = load ptr, ptr %3, align 8, !dbg !47
  %13 = load atomic i32, ptr %12 monotonic, align 4, !dbg !48
  store i32 %13, ptr %7, align 4, !dbg !48
  %14 = load i32, ptr %7, align 4, !dbg !48
  store i32 %14, ptr %6, align 4, !dbg !46
  call void @llvm.dbg.declare(metadata ptr %8, metadata !49, metadata !DIExpression()), !dbg !50
  %15 = load ptr, ptr %4, align 8, !dbg !51
  %16 = load i32, ptr %6, align 4, !dbg !52
  %17 = call i32 %15(i32 noundef %16), !dbg !51
  store i32 %17, ptr %8, align 4, !dbg !50
  %18 = load ptr, ptr %3, align 8, !dbg !53
  %19 = load i32, ptr %8, align 4, !dbg !54
  store i32 %19, ptr %9, align 4, !dbg !55
  %20 = load i32, ptr %6, align 4, !dbg !55
  %21 = load i32, ptr %9, align 4, !dbg !55
  %22 = cmpxchg weak ptr %18, i32 %20, i32 %21 monotonic monotonic, align 4, !dbg !55
  %23 = extractvalue { i32, i1 } %22, 0, !dbg !55
  %24 = extractvalue { i32, i1 } %22, 1, !dbg !55
  br i1 %24, label %26, label %25, !dbg !55

25:                                               ; preds = %11
  store i32 %23, ptr %6, align 4, !dbg !55
  br label %26, !dbg !55

26:                                               ; preds = %25, %11
  %27 = zext i1 %24 to i8, !dbg !55
  store i8 %27, ptr %10, align 1, !dbg !55
  %28 = load i8, ptr %10, align 1, !dbg !55
  %29 = trunc i8 %28 to i1, !dbg !55
  %30 = zext i1 %29 to i8, !dbg !56
  store i8 %30, ptr %5, align 1, !dbg !56
  br label %31, !dbg !57

31:                                               ; preds = %26
  %32 = load i8, ptr %5, align 1, !dbg !58
  %33 = trunc i8 %32 to i1, !dbg !58
  %34 = xor i1 %33, true, !dbg !59
  br i1 %34, label %11, label %35, !dbg !57, !llvm.loop !60

35:                                               ; preds = %31
  ret void, !dbg !63
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @callback(ptr noundef %0) #0 !dbg !64 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !67, metadata !DIExpression()), !dbg !68
  call void @llvm.dbg.declare(metadata ptr %3, metadata !69, metadata !DIExpression()), !dbg !71
  store i32 0, ptr %3, align 4, !dbg !71
  br label %4, !dbg !72

4:                                                ; preds = %8, %1
  %5 = load i32, ptr %3, align 4, !dbg !73
  %6 = icmp slt i32 %5, 1000, !dbg !75
  br i1 %6, label %7, label %11, !dbg !76

7:                                                ; preds = %4
  call void @atomic_fn(ptr noundef @var, ptr noundef @increment), !dbg !77
  br label %8, !dbg !79

8:                                                ; preds = %7
  %9 = load i32, ptr %3, align 4, !dbg !80
  %10 = add nsw i32 %9, 1, !dbg !80
  store i32 %10, ptr %3, align 4, !dbg !80
  br label %4, !dbg !81, !llvm.loop !82

11:                                               ; preds = %4
  ret ptr null, !dbg !84
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !85 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !90, metadata !DIExpression()), !dbg !91
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !92, metadata !DIExpression()), !dbg !93
  call void @llvm.dbg.declare(metadata ptr %6, metadata !94, metadata !DIExpression()), !dbg !98
  store i64 0, ptr %6, align 8, !dbg !98
  call void @llvm.dbg.declare(metadata ptr %7, metadata !99, metadata !DIExpression()), !dbg !100
  store i64 0, ptr %7, align 8, !dbg !100
  call void @llvm.dbg.declare(metadata ptr %8, metadata !101, metadata !DIExpression()), !dbg !102
  store i64 0, ptr %8, align 8, !dbg !102
  call void @llvm.dbg.declare(metadata ptr %9, metadata !103, metadata !DIExpression()), !dbg !104
  store i64 0, ptr %9, align 8, !dbg !104
  %10 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @callback, ptr noundef null) #4, !dbg !105
  %11 = icmp ne i32 %10, 0, !dbg !107
  br i1 %11, label %12, label %13, !dbg !108

12:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !109
  br label %36, !dbg !109

13:                                               ; preds = %2
  %14 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @callback, ptr noundef null) #4, !dbg !111
  %15 = icmp ne i32 %14, 0, !dbg !113
  br i1 %15, label %16, label %17, !dbg !114

16:                                               ; preds = %13
  store i32 -1, ptr %3, align 4, !dbg !115
  br label %36, !dbg !115

17:                                               ; preds = %13
  %18 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @callback, ptr noundef null) #4, !dbg !117
  %19 = icmp ne i32 %18, 0, !dbg !119
  br i1 %19, label %20, label %21, !dbg !120

20:                                               ; preds = %17
  store i32 -1, ptr %3, align 4, !dbg !121
  br label %36, !dbg !121

21:                                               ; preds = %17
  %22 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @callback, ptr noundef null) #4, !dbg !123
  %23 = icmp ne i32 %22, 0, !dbg !125
  br i1 %23, label %24, label %25, !dbg !126

24:                                               ; preds = %21
  store i32 -1, ptr %3, align 4, !dbg !127
  br label %36, !dbg !127

25:                                               ; preds = %21
  %26 = load i64, ptr %6, align 8, !dbg !129
  %27 = call i32 @pthread_join(i64 noundef %26, ptr noundef null), !dbg !130
  %28 = load i64, ptr %7, align 8, !dbg !131
  %29 = call i32 @pthread_join(i64 noundef %28, ptr noundef null), !dbg !132
  %30 = load i64, ptr %8, align 8, !dbg !133
  %31 = call i32 @pthread_join(i64 noundef %30, ptr noundef null), !dbg !134
  %32 = load i64, ptr %9, align 8, !dbg !135
  %33 = call i32 @pthread_join(i64 noundef %32, ptr noundef null), !dbg !136
  %34 = load i32, ptr @var, align 4, !dbg !137
  %35 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %34), !dbg !138
  store i32 0, ptr %3, align 4, !dbg !139
  br label %36, !dbg !139

36:                                               ; preds = %25, %24, %20, %16, %12
  %37 = load i32, ptr %3, align 4, !dbg !140
  ret i32 %37, !dbg !140
}

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #2

declare i32 @pthread_join(i64 noundef, ptr noundef) #3

declare i32 @printf(ptr noundef, ...) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!14, !15, !16, !17, !18, !19, !20}
!llvm.ident = !{!21}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "var", scope: !2, file: !3, line: 5, type: !13, isLocal: false, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !6, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "atomic_fn/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "920e5c3496a7e59621ce2d57fe7bcd21")
!4 = !{!5}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!6 = !{!0, !7}
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !3, line: 52, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !10, size: 32, elements: !11)
!10 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!11 = !{!12}
!12 = !DISubrange(count: 4)
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !{i32 7, !"Dwarf Version", i32 5}
!15 = !{i32 2, !"Debug Info Version", i32 3}
!16 = !{i32 1, !"wchar_size", i32 4}
!17 = !{i32 8, !"PIC Level", i32 2}
!18 = !{i32 7, !"PIE Level", i32 2}
!19 = !{i32 7, !"uwtable", i32 2}
!20 = !{i32 7, !"frame-pointer", i32 2}
!21 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!22 = distinct !DISubprogram(name: "increment", scope: !3, file: !3, line: 7, type: !23, scopeLine: 7, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !25)
!23 = !DISubroutineType(types: !24)
!24 = !{!13, !13}
!25 = !{}
!26 = !DILocalVariable(name: "x", arg: 1, scope: !22, file: !3, line: 7, type: !13)
!27 = !DILocation(line: 7, column: 19, scope: !22)
!28 = !DILocation(line: 8, column: 9, scope: !22)
!29 = !DILocation(line: 8, column: 11, scope: !22)
!30 = !DILocation(line: 8, column: 2, scope: !22)
!31 = distinct !DISubprogram(name: "atomic_fn", scope: !3, file: !3, line: 11, type: !32, scopeLine: 11, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !25)
!32 = !DISubroutineType(types: !33)
!33 = !{null, !34, !35}
!34 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !13, size: 64)
!35 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !23, size: 64)
!36 = !DILocalVariable(name: "x", arg: 1, scope: !31, file: !3, line: 11, type: !34)
!37 = !DILocation(line: 11, column: 21, scope: !31)
!38 = !DILocalVariable(name: "fn", arg: 2, scope: !31, file: !3, line: 11, type: !35)
!39 = !DILocation(line: 11, column: 30, scope: !31)
!40 = !DILocalVariable(name: "success", scope: !31, file: !3, line: 12, type: !41)
!41 = !DIBasicType(name: "_Bool", size: 8, encoding: DW_ATE_boolean)
!42 = !DILocation(line: 12, column: 7, scope: !31)
!43 = !DILocation(line: 13, column: 2, scope: !31)
!44 = !DILocalVariable(name: "old", scope: !45, file: !3, line: 14, type: !13)
!45 = distinct !DILexicalBlock(scope: !31, file: !3, line: 13, column: 5)
!46 = !DILocation(line: 14, column: 7, scope: !45)
!47 = !DILocation(line: 14, column: 29, scope: !45)
!48 = !DILocation(line: 14, column: 13, scope: !45)
!49 = !DILocalVariable(name: "new", scope: !45, file: !3, line: 15, type: !13)
!50 = !DILocation(line: 15, column: 7, scope: !45)
!51 = !DILocation(line: 15, column: 13, scope: !45)
!52 = !DILocation(line: 15, column: 16, scope: !45)
!53 = !DILocation(line: 16, column: 41, scope: !45)
!54 = !DILocation(line: 16, column: 50, scope: !45)
!55 = !DILocation(line: 16, column: 13, scope: !45)
!56 = !DILocation(line: 16, column: 11, scope: !45)
!57 = !DILocation(line: 17, column: 2, scope: !45)
!58 = !DILocation(line: 17, column: 11, scope: !31)
!59 = !DILocation(line: 17, column: 10, scope: !31)
!60 = distinct !{!60, !43, !61, !62}
!61 = !DILocation(line: 17, column: 18, scope: !31)
!62 = !{!"llvm.loop.mustprogress"}
!63 = !DILocation(line: 18, column: 1, scope: !31)
!64 = distinct !DISubprogram(name: "callback", scope: !3, file: !3, line: 20, type: !65, scopeLine: 20, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !25)
!65 = !DISubroutineType(types: !66)
!66 = !{!5, !5}
!67 = !DILocalVariable(name: "args", arg: 1, scope: !64, file: !3, line: 20, type: !5)
!68 = !DILocation(line: 20, column: 22, scope: !64)
!69 = !DILocalVariable(name: "i", scope: !70, file: !3, line: 21, type: !13)
!70 = distinct !DILexicalBlock(scope: !64, file: !3, line: 21, column: 2)
!71 = !DILocation(line: 21, column: 11, scope: !70)
!72 = !DILocation(line: 21, column: 7, scope: !70)
!73 = !DILocation(line: 21, column: 18, scope: !74)
!74 = distinct !DILexicalBlock(scope: !70, file: !3, line: 21, column: 2)
!75 = !DILocation(line: 21, column: 20, scope: !74)
!76 = !DILocation(line: 21, column: 2, scope: !70)
!77 = !DILocation(line: 22, column: 3, scope: !78)
!78 = distinct !DILexicalBlock(scope: !74, file: !3, line: 21, column: 33)
!79 = !DILocation(line: 23, column: 2, scope: !78)
!80 = !DILocation(line: 21, column: 29, scope: !74)
!81 = !DILocation(line: 21, column: 2, scope: !74)
!82 = distinct !{!82, !76, !83, !62}
!83 = !DILocation(line: 23, column: 2, scope: !70)
!84 = !DILocation(line: 25, column: 2, scope: !64)
!85 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 28, type: !86, scopeLine: 29, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !25)
!86 = !DISubroutineType(types: !87)
!87 = !{!13, !13, !88}
!88 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !89, size: 64)
!89 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !10, size: 64)
!90 = !DILocalVariable(name: "argc", arg: 1, scope: !85, file: !3, line: 28, type: !13)
!91 = !DILocation(line: 28, column: 15, scope: !85)
!92 = !DILocalVariable(name: "argv", arg: 2, scope: !85, file: !3, line: 28, type: !88)
!93 = !DILocation(line: 28, column: 27, scope: !85)
!94 = !DILocalVariable(name: "tid_0", scope: !85, file: !3, line: 30, type: !95)
!95 = !DIDerivedType(tag: DW_TAG_typedef, name: "pthread_t", file: !96, line: 27, baseType: !97)
!96 = !DIFile(filename: "/usr/include/bits/pthreadtypes.h", directory: "", checksumkind: CSK_MD5, checksum: "cbf5435bd7bfed052b1a09633f314dde")
!97 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!98 = !DILocation(line: 30, column: 12, scope: !85)
!99 = !DILocalVariable(name: "tid_1", scope: !85, file: !3, line: 31, type: !95)
!100 = !DILocation(line: 31, column: 12, scope: !85)
!101 = !DILocalVariable(name: "tid_2", scope: !85, file: !3, line: 32, type: !95)
!102 = !DILocation(line: 32, column: 12, scope: !85)
!103 = !DILocalVariable(name: "tid_3", scope: !85, file: !3, line: 33, type: !95)
!104 = !DILocation(line: 33, column: 12, scope: !85)
!105 = !DILocation(line: 34, column: 6, scope: !106)
!106 = distinct !DILexicalBlock(scope: !85, file: !3, line: 34, column: 6)
!107 = !DILocation(line: 34, column: 51, scope: !106)
!108 = !DILocation(line: 34, column: 6, scope: !85)
!109 = !DILocation(line: 35, column: 3, scope: !110)
!110 = distinct !DILexicalBlock(scope: !106, file: !3, line: 34, column: 57)
!111 = !DILocation(line: 37, column: 6, scope: !112)
!112 = distinct !DILexicalBlock(scope: !85, file: !3, line: 37, column: 6)
!113 = !DILocation(line: 37, column: 51, scope: !112)
!114 = !DILocation(line: 37, column: 6, scope: !85)
!115 = !DILocation(line: 38, column: 3, scope: !116)
!116 = distinct !DILexicalBlock(scope: !112, file: !3, line: 37, column: 57)
!117 = !DILocation(line: 40, column: 6, scope: !118)
!118 = distinct !DILexicalBlock(scope: !85, file: !3, line: 40, column: 6)
!119 = !DILocation(line: 40, column: 51, scope: !118)
!120 = !DILocation(line: 40, column: 6, scope: !85)
!121 = !DILocation(line: 41, column: 3, scope: !122)
!122 = distinct !DILexicalBlock(scope: !118, file: !3, line: 40, column: 57)
!123 = !DILocation(line: 43, column: 6, scope: !124)
!124 = distinct !DILexicalBlock(scope: !85, file: !3, line: 43, column: 6)
!125 = !DILocation(line: 43, column: 51, scope: !124)
!126 = !DILocation(line: 43, column: 6, scope: !85)
!127 = !DILocation(line: 44, column: 3, scope: !128)
!128 = distinct !DILexicalBlock(scope: !124, file: !3, line: 43, column: 57)
!129 = !DILocation(line: 47, column: 15, scope: !85)
!130 = !DILocation(line: 47, column: 2, scope: !85)
!131 = !DILocation(line: 48, column: 15, scope: !85)
!132 = !DILocation(line: 48, column: 2, scope: !85)
!133 = !DILocation(line: 49, column: 15, scope: !85)
!134 = !DILocation(line: 49, column: 2, scope: !85)
!135 = !DILocation(line: 50, column: 15, scope: !85)
!136 = !DILocation(line: 50, column: 2, scope: !85)
!137 = !DILocation(line: 52, column: 17, scope: !85)
!138 = !DILocation(line: 52, column: 2, scope: !85)
!139 = !DILocation(line: 54, column: 2, scope: !85)
!140 = !DILocation(line: 55, column: 1, scope: !85)
