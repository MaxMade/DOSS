; ModuleID = 'main_variadic_add_mul/test.c'
source_filename = "main_variadic_add_mul/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i64 @vmul(i64 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i64, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  store i64 %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !24, metadata !DIExpression()), !dbg !25
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !26, metadata !DIExpression()), !dbg !27
  call void @llvm.dbg.declare(metadata ptr %5, metadata !28, metadata !DIExpression()), !dbg !29
  store i64 1, ptr %5, align 8, !dbg !29
  call void @llvm.dbg.declare(metadata ptr %6, metadata !30, metadata !DIExpression()), !dbg !32
  store i64 0, ptr %6, align 8, !dbg !32
  br label %7, !dbg !33

7:                                                ; preds = %30, %2
  %8 = load i64, ptr %6, align 8, !dbg !34
  %9 = load i64, ptr %3, align 8, !dbg !36
  %10 = icmp ult i64 %8, %9, !dbg !37
  br i1 %10, label %11, label %33, !dbg !38

11:                                               ; preds = %7
  %12 = load ptr, ptr %4, align 8, !dbg !39
  %13 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 0, !dbg !39
  %14 = load i32, ptr %13, align 8, !dbg !39
  %15 = icmp ule i32 %14, 40, !dbg !39
  br i1 %15, label %16, label %21, !dbg !39

16:                                               ; preds = %11
  %17 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 3, !dbg !39
  %18 = load ptr, ptr %17, align 8, !dbg !39
  %19 = getelementptr i8, ptr %18, i32 %14, !dbg !39
  %20 = add i32 %14, 8, !dbg !39
  store i32 %20, ptr %13, align 8, !dbg !39
  br label %25, !dbg !39

21:                                               ; preds = %11
  %22 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 2, !dbg !39
  %23 = load ptr, ptr %22, align 8, !dbg !39
  %24 = getelementptr i8, ptr %23, i32 8, !dbg !39
  store ptr %24, ptr %22, align 8, !dbg !39
  br label %25, !dbg !39

25:                                               ; preds = %21, %16
  %26 = phi ptr [ %19, %16 ], [ %23, %21 ], !dbg !39
  %27 = load i64, ptr %26, align 8, !dbg !39
  %28 = load i64, ptr %5, align 8, !dbg !40
  %29 = mul i64 %28, %27, !dbg !40
  store i64 %29, ptr %5, align 8, !dbg !40
  br label %30, !dbg !41

30:                                               ; preds = %25
  %31 = load i64, ptr %6, align 8, !dbg !42
  %32 = add i64 %31, 1, !dbg !42
  store i64 %32, ptr %6, align 8, !dbg !42
  br label %7, !dbg !43, !llvm.loop !44

33:                                               ; preds = %7
  %34 = load i64, ptr %5, align 8, !dbg !47
  ret i64 %34, !dbg !48
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i64 @mul(i64 noundef %0, ...) #0 !dbg !49 {
  %2 = alloca i64, align 8
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  %4 = alloca i64, align 8
  store i64 %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !52, metadata !DIExpression()), !dbg !53
  call void @llvm.dbg.declare(metadata ptr %3, metadata !54, metadata !DIExpression()), !dbg !61
  %5 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !62
  call void @llvm.va_start(ptr %5), !dbg !62
  call void @llvm.dbg.declare(metadata ptr %4, metadata !63, metadata !DIExpression()), !dbg !64
  %6 = load i64, ptr %2, align 8, !dbg !65
  %7 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !66
  %8 = call i64 @vmul(i64 noundef %6, ptr noundef %7), !dbg !67
  store i64 %8, ptr %4, align 8, !dbg !64
  %9 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !68
  call void @llvm.va_end(ptr %9), !dbg !68
  %10 = load i64, ptr %4, align 8, !dbg !69
  ret i64 %10, !dbg !70
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i64 @sum(i64 noundef %0, ...) #0 !dbg !71 {
  %2 = alloca i64, align 8
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  store i64 %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !72, metadata !DIExpression()), !dbg !73
  call void @llvm.dbg.declare(metadata ptr %3, metadata !74, metadata !DIExpression()), !dbg !75
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !76
  call void @llvm.va_start(ptr %6), !dbg !76
  call void @llvm.dbg.declare(metadata ptr %4, metadata !77, metadata !DIExpression()), !dbg !78
  store i64 0, ptr %4, align 8, !dbg !78
  call void @llvm.dbg.declare(metadata ptr %5, metadata !79, metadata !DIExpression()), !dbg !81
  store i64 0, ptr %5, align 8, !dbg !81
  br label %7, !dbg !82

7:                                                ; preds = %30, %1
  %8 = load i64, ptr %5, align 8, !dbg !83
  %9 = load i64, ptr %2, align 8, !dbg !85
  %10 = icmp ult i64 %8, %9, !dbg !86
  br i1 %10, label %11, label %33, !dbg !87

11:                                               ; preds = %7
  %12 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !88
  %13 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 0, !dbg !88
  %14 = load i32, ptr %13, align 16, !dbg !88
  %15 = icmp ule i32 %14, 40, !dbg !88
  br i1 %15, label %16, label %21, !dbg !88

16:                                               ; preds = %11
  %17 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 3, !dbg !88
  %18 = load ptr, ptr %17, align 16, !dbg !88
  %19 = getelementptr i8, ptr %18, i32 %14, !dbg !88
  %20 = add i32 %14, 8, !dbg !88
  store i32 %20, ptr %13, align 16, !dbg !88
  br label %25, !dbg !88

21:                                               ; preds = %11
  %22 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 2, !dbg !88
  %23 = load ptr, ptr %22, align 8, !dbg !88
  %24 = getelementptr i8, ptr %23, i32 8, !dbg !88
  store ptr %24, ptr %22, align 8, !dbg !88
  br label %25, !dbg !88

25:                                               ; preds = %21, %16
  %26 = phi ptr [ %19, %16 ], [ %23, %21 ], !dbg !88
  %27 = load i64, ptr %26, align 8, !dbg !88
  %28 = load i64, ptr %4, align 8, !dbg !89
  %29 = add i64 %28, %27, !dbg !89
  store i64 %29, ptr %4, align 8, !dbg !89
  br label %30, !dbg !90

30:                                               ; preds = %25
  %31 = load i64, ptr %5, align 8, !dbg !91
  %32 = add i64 %31, 1, !dbg !91
  store i64 %32, ptr %5, align 8, !dbg !91
  br label %7, !dbg !92, !llvm.loop !93

33:                                               ; preds = %7
  %34 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !95
  call void @llvm.va_end(ptr %34), !dbg !95
  %35 = load i64, ptr %4, align 8, !dbg !96
  ret i64 %35, !dbg !97
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !98 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !105, metadata !DIExpression()), !dbg !106
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !107, metadata !DIExpression()), !dbg !108
  %6 = call i64 (i64, ...) @mul(i64 noundef 5, i64 noundef 1, i64 noundef 2, i64 noundef 3, i64 noundef 4, i64 noundef 5), !dbg !109
  %7 = icmp ne i64 %6, 120, !dbg !111
  br i1 %7, label %8, label %9, !dbg !112

8:                                                ; preds = %2
  store i32 1, ptr %3, align 4, !dbg !113
  br label %12, !dbg !113

9:                                                ; preds = %2
  %10 = call i64 (i64, ...) @sum(i64 noundef 5, i64 noundef 1, i64 noundef 2, i64 noundef 3, i64 noundef 4, i64 noundef 5), !dbg !114
  %11 = trunc i64 %10 to i32, !dbg !114
  store i32 %11, ptr %3, align 4, !dbg !115
  br label %12, !dbg !115

12:                                               ; preds = %9, %8
  %13 = load i32, ptr %3, align 4, !dbg !116
  ret i32 %13, !dbg !116
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_variadic_add_mul/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "6eef81b6b45e458af0af13e1d4650de0")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "vmul", scope: !1, file: !1, line: 10, type: !11, scopeLine: 10, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !23)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "unsigned long long", size: 64, encoding: DW_ATE_unsigned)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !16)
!16 = !{!17, !19, !20, !22}
!17 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !15, file: !1, baseType: !18, size: 32)
!18 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!19 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !15, file: !1, baseType: !18, size: 32, offset: 32)
!20 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !15, file: !1, baseType: !21, size: 64, offset: 64)
!21 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!22 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !15, file: !1, baseType: !21, size: 64, offset: 128)
!23 = !{}
!24 = !DILocalVariable(name: "n", arg: 1, scope: !10, file: !1, line: 10, type: !13)
!25 = !DILocation(line: 10, column: 44, scope: !10)
!26 = !DILocalVariable(name: "ap", arg: 2, scope: !10, file: !1, line: 10, type: !14)
!27 = !DILocation(line: 10, column: 55, scope: !10)
!28 = !DILocalVariable(name: "res", scope: !10, file: !1, line: 11, type: !13)
!29 = !DILocation(line: 11, column: 21, scope: !10)
!30 = !DILocalVariable(name: "i", scope: !31, file: !1, line: 12, type: !13)
!31 = distinct !DILexicalBlock(scope: !10, file: !1, line: 12, column: 2)
!32 = !DILocation(line: 12, column: 26, scope: !31)
!33 = !DILocation(line: 12, column: 7, scope: !31)
!34 = !DILocation(line: 12, column: 33, scope: !35)
!35 = distinct !DILexicalBlock(scope: !31, file: !1, line: 12, column: 2)
!36 = !DILocation(line: 12, column: 37, scope: !35)
!37 = !DILocation(line: 12, column: 35, scope: !35)
!38 = !DILocation(line: 12, column: 2, scope: !31)
!39 = !DILocation(line: 13, column: 10, scope: !35)
!40 = !DILocation(line: 13, column: 7, scope: !35)
!41 = !DILocation(line: 13, column: 3, scope: !35)
!42 = !DILocation(line: 12, column: 41, scope: !35)
!43 = !DILocation(line: 12, column: 2, scope: !35)
!44 = distinct !{!44, !38, !45, !46}
!45 = !DILocation(line: 13, column: 10, scope: !31)
!46 = !{!"llvm.loop.mustprogress"}
!47 = !DILocation(line: 15, column: 9, scope: !10)
!48 = !DILocation(line: 15, column: 2, scope: !10)
!49 = distinct !DISubprogram(name: "mul", scope: !1, file: !1, line: 18, type: !50, scopeLine: 18, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !23)
!50 = !DISubroutineType(types: !51)
!51 = !{!13, !13, null}
!52 = !DILocalVariable(name: "n", arg: 1, scope: !49, file: !1, line: 18, type: !13)
!53 = !DILocation(line: 18, column: 43, scope: !49)
!54 = !DILocalVariable(name: "ap", scope: !49, file: !1, line: 19, type: !55)
!55 = !DIDerivedType(tag: DW_TAG_typedef, name: "va_list", file: !56, line: 12, baseType: !57)
!56 = !DIFile(filename: "./include/__stdarg_va_list.h", directory: "", checksumkind: CSK_MD5, checksum: "7bd78a282b99fcfe41a9e3c566d14f7d")
!57 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !1, baseType: !58)
!58 = !DICompositeType(tag: DW_TAG_array_type, baseType: !15, size: 192, elements: !59)
!59 = !{!60}
!60 = !DISubrange(count: 1)
!61 = !DILocation(line: 19, column: 10, scope: !49)
!62 = !DILocation(line: 20, column: 2, scope: !49)
!63 = !DILocalVariable(name: "res", scope: !49, file: !1, line: 21, type: !13)
!64 = !DILocation(line: 21, column: 21, scope: !49)
!65 = !DILocation(line: 21, column: 32, scope: !49)
!66 = !DILocation(line: 21, column: 35, scope: !49)
!67 = !DILocation(line: 21, column: 27, scope: !49)
!68 = !DILocation(line: 22, column: 2, scope: !49)
!69 = !DILocation(line: 23, column: 9, scope: !49)
!70 = !DILocation(line: 23, column: 2, scope: !49)
!71 = distinct !DISubprogram(name: "sum", scope: !1, file: !1, line: 26, type: !50, scopeLine: 26, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !23)
!72 = !DILocalVariable(name: "n", arg: 1, scope: !71, file: !1, line: 26, type: !13)
!73 = !DILocation(line: 26, column: 43, scope: !71)
!74 = !DILocalVariable(name: "ap", scope: !71, file: !1, line: 27, type: !55)
!75 = !DILocation(line: 27, column: 10, scope: !71)
!76 = !DILocation(line: 28, column: 2, scope: !71)
!77 = !DILocalVariable(name: "s", scope: !71, file: !1, line: 30, type: !13)
!78 = !DILocation(line: 30, column: 21, scope: !71)
!79 = !DILocalVariable(name: "i", scope: !80, file: !1, line: 31, type: !13)
!80 = distinct !DILexicalBlock(scope: !71, file: !1, line: 31, column: 2)
!81 = !DILocation(line: 31, column: 26, scope: !80)
!82 = !DILocation(line: 31, column: 7, scope: !80)
!83 = !DILocation(line: 31, column: 33, scope: !84)
!84 = distinct !DILexicalBlock(scope: !80, file: !1, line: 31, column: 2)
!85 = !DILocation(line: 31, column: 37, scope: !84)
!86 = !DILocation(line: 31, column: 35, scope: !84)
!87 = !DILocation(line: 31, column: 2, scope: !80)
!88 = !DILocation(line: 32, column: 8, scope: !84)
!89 = !DILocation(line: 32, column: 5, scope: !84)
!90 = !DILocation(line: 32, column: 3, scope: !84)
!91 = !DILocation(line: 31, column: 41, scope: !84)
!92 = !DILocation(line: 31, column: 2, scope: !84)
!93 = distinct !{!93, !87, !94, !46}
!94 = !DILocation(line: 32, column: 8, scope: !80)
!95 = !DILocation(line: 34, column: 2, scope: !71)
!96 = !DILocation(line: 35, column: 9, scope: !71)
!97 = !DILocation(line: 35, column: 2, scope: !71)
!98 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 38, type: !99, scopeLine: 38, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !23)
!99 = !DISubroutineType(types: !100)
!100 = !{!101, !101, !102}
!101 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!102 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !103, size: 64)
!103 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !104, size: 64)
!104 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!105 = !DILocalVariable(name: "argc", arg: 1, scope: !98, file: !1, line: 38, type: !101)
!106 = !DILocation(line: 38, column: 14, scope: !98)
!107 = !DILocalVariable(name: "argv", arg: 2, scope: !98, file: !1, line: 38, type: !102)
!108 = !DILocation(line: 38, column: 27, scope: !98)
!109 = !DILocation(line: 39, column: 6, scope: !110)
!110 = distinct !DILexicalBlock(scope: !98, file: !1, line: 39, column: 6)
!111 = !DILocation(line: 39, column: 43, scope: !110)
!112 = !DILocation(line: 39, column: 6, scope: !98)
!113 = !DILocation(line: 40, column: 3, scope: !110)
!114 = !DILocation(line: 42, column: 9, scope: !98)
!115 = !DILocation(line: 42, column: 2, scope: !98)
!116 = !DILocation(line: 43, column: 1, scope: !98)
