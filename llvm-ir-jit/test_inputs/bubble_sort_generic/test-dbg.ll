; ModuleID = 'bubble_sort_generic/test.c'
source_filename = "bubble_sort_generic/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.arr = private unnamed_addr constant [4 x i32] [i32 4, i32 3, i32 2, i32 1], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @swap(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 !dbg !10 {
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !16, metadata !DIExpression()), !dbg !17
  store i32 %1, ptr %5, align 4
  call void @llvm.dbg.declare(metadata ptr %5, metadata !18, metadata !DIExpression()), !dbg !19
  store i32 %2, ptr %6, align 4
  call void @llvm.dbg.declare(metadata ptr %6, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %7, metadata !22, metadata !DIExpression()), !dbg !23
  %8 = load ptr, ptr %4, align 8, !dbg !24
  %9 = load i32, ptr %5, align 4, !dbg !25
  %10 = sext i32 %9 to i64, !dbg !24
  %11 = getelementptr inbounds i32, ptr %8, i64 %10, !dbg !24
  %12 = load i32, ptr %11, align 4, !dbg !24
  store i32 %12, ptr %7, align 4, !dbg !23
  %13 = load ptr, ptr %4, align 8, !dbg !26
  %14 = load i32, ptr %6, align 4, !dbg !27
  %15 = sext i32 %14 to i64, !dbg !26
  %16 = getelementptr inbounds i32, ptr %13, i64 %15, !dbg !26
  %17 = load i32, ptr %16, align 4, !dbg !26
  %18 = load ptr, ptr %4, align 8, !dbg !28
  %19 = load i32, ptr %5, align 4, !dbg !29
  %20 = sext i32 %19 to i64, !dbg !28
  %21 = getelementptr inbounds i32, ptr %18, i64 %20, !dbg !28
  store i32 %17, ptr %21, align 4, !dbg !30
  %22 = load i32, ptr %7, align 4, !dbg !31
  %23 = load ptr, ptr %4, align 8, !dbg !32
  %24 = load i32, ptr %6, align 4, !dbg !33
  %25 = sext i32 %24 to i64, !dbg !32
  %26 = getelementptr inbounds i32, ptr %23, i64 %25, !dbg !32
  store i32 %22, ptr %26, align 4, !dbg !34
  ret void, !dbg !35
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @bubbleSort(ptr noundef %0, i32 noundef %1) #0 !dbg !36 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !39, metadata !DIExpression()), !dbg !40
  store i32 %1, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !41, metadata !DIExpression()), !dbg !42
  call void @llvm.dbg.declare(metadata ptr %5, metadata !43, metadata !DIExpression()), !dbg !45
  store i32 0, ptr %5, align 4, !dbg !45
  br label %7, !dbg !46

7:                                                ; preds = %43, %2
  %8 = load i32, ptr %5, align 4, !dbg !47
  %9 = load i32, ptr %4, align 4, !dbg !49
  %10 = sub nsw i32 %9, 1, !dbg !50
  %11 = icmp slt i32 %8, %10, !dbg !51
  br i1 %11, label %12, label %46, !dbg !52

12:                                               ; preds = %7
  call void @llvm.dbg.declare(metadata ptr %6, metadata !53, metadata !DIExpression()), !dbg !56
  store i32 0, ptr %6, align 4, !dbg !56
  br label %13, !dbg !57

13:                                               ; preds = %39, %12
  %14 = load i32, ptr %6, align 4, !dbg !58
  %15 = load i32, ptr %4, align 4, !dbg !60
  %16 = load i32, ptr %5, align 4, !dbg !61
  %17 = sub nsw i32 %15, %16, !dbg !62
  %18 = sub nsw i32 %17, 1, !dbg !63
  %19 = icmp slt i32 %14, %18, !dbg !64
  br i1 %19, label %20, label %42, !dbg !65

20:                                               ; preds = %13
  %21 = load ptr, ptr %3, align 8, !dbg !66
  %22 = load i32, ptr %6, align 4, !dbg !69
  %23 = sext i32 %22 to i64, !dbg !66
  %24 = getelementptr inbounds i32, ptr %21, i64 %23, !dbg !66
  %25 = load i32, ptr %24, align 4, !dbg !66
  %26 = load ptr, ptr %3, align 8, !dbg !70
  %27 = load i32, ptr %6, align 4, !dbg !71
  %28 = add nsw i32 %27, 1, !dbg !72
  %29 = sext i32 %28 to i64, !dbg !70
  %30 = getelementptr inbounds i32, ptr %26, i64 %29, !dbg !70
  %31 = load i32, ptr %30, align 4, !dbg !70
  %32 = icmp sgt i32 %25, %31, !dbg !73
  br i1 %32, label %33, label %38, !dbg !74

33:                                               ; preds = %20
  %34 = load ptr, ptr %3, align 8, !dbg !75
  %35 = load i32, ptr %6, align 4, !dbg !77
  %36 = load i32, ptr %6, align 4, !dbg !78
  %37 = add nsw i32 %36, 1, !dbg !79
  call void @swap(ptr noundef %34, i32 noundef %35, i32 noundef %37), !dbg !80
  br label %38, !dbg !81

38:                                               ; preds = %33, %20
  br label %39, !dbg !82

39:                                               ; preds = %38
  %40 = load i32, ptr %6, align 4, !dbg !83
  %41 = add nsw i32 %40, 1, !dbg !83
  store i32 %41, ptr %6, align 4, !dbg !83
  br label %13, !dbg !84, !llvm.loop !85

42:                                               ; preds = %13
  br label %43, !dbg !88

43:                                               ; preds = %42
  %44 = load i32, ptr %5, align 4, !dbg !89
  %45 = add nsw i32 %44, 1, !dbg !89
  store i32 %45, ptr %5, align 4, !dbg !89
  br label %7, !dbg !90, !llvm.loop !91

46:                                               ; preds = %7
  ret void, !dbg !93
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !94 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [4 x i32], align 16
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !100, metadata !DIExpression()), !dbg !101
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !102, metadata !DIExpression()), !dbg !103
  call void @llvm.dbg.declare(metadata ptr %6, metadata !104, metadata !DIExpression()), !dbg !108
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.arr, i64 16, i1 false), !dbg !108
  %7 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 0, !dbg !109
  call void @bubbleSort(ptr noundef %7, i32 noundef 4), !dbg !110
  %8 = load i32, ptr %4, align 4, !dbg !111
  %9 = sext i32 %8 to i64, !dbg !112
  %10 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %9, !dbg !112
  %11 = load i32, ptr %10, align 4, !dbg !112
  ret i32 %11, !dbg !113
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "bubble_sort_generic/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "1c81c2ccf190427db497e2463870f321")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "swap", scope: !1, file: !1, line: 3, type: !11, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !15)
!11 = !DISubroutineType(types: !12)
!12 = !{null, !13, !14, !14}
!13 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !14, size: 64)
!14 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!15 = !{}
!16 = !DILocalVariable(name: "arr", arg: 1, scope: !10, file: !1, line: 3, type: !13)
!17 = !DILocation(line: 3, column: 15, scope: !10)
!18 = !DILocalVariable(name: "idx_a", arg: 2, scope: !10, file: !1, line: 3, type: !14)
!19 = !DILocation(line: 3, column: 26, scope: !10)
!20 = !DILocalVariable(name: "idx_b", arg: 3, scope: !10, file: !1, line: 3, type: !14)
!21 = !DILocation(line: 3, column: 37, scope: !10)
!22 = !DILocalVariable(name: "temp", scope: !10, file: !1, line: 4, type: !14)
!23 = !DILocation(line: 4, column: 6, scope: !10)
!24 = !DILocation(line: 4, column: 13, scope: !10)
!25 = !DILocation(line: 4, column: 17, scope: !10)
!26 = !DILocation(line: 5, column: 15, scope: !10)
!27 = !DILocation(line: 5, column: 19, scope: !10)
!28 = !DILocation(line: 5, column: 2, scope: !10)
!29 = !DILocation(line: 5, column: 6, scope: !10)
!30 = !DILocation(line: 5, column: 13, scope: !10)
!31 = !DILocation(line: 6, column: 15, scope: !10)
!32 = !DILocation(line: 6, column: 2, scope: !10)
!33 = !DILocation(line: 6, column: 6, scope: !10)
!34 = !DILocation(line: 6, column: 13, scope: !10)
!35 = !DILocation(line: 7, column: 1, scope: !10)
!36 = distinct !DISubprogram(name: "bubbleSort", scope: !1, file: !1, line: 9, type: !37, scopeLine: 9, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !15)
!37 = !DISubroutineType(types: !38)
!38 = !{null, !13, !14}
!39 = !DILocalVariable(name: "arr", arg: 1, scope: !36, file: !1, line: 9, type: !13)
!40 = !DILocation(line: 9, column: 21, scope: !36)
!41 = !DILocalVariable(name: "n", arg: 2, scope: !36, file: !1, line: 9, type: !14)
!42 = !DILocation(line: 9, column: 32, scope: !36)
!43 = !DILocalVariable(name: "i", scope: !44, file: !1, line: 10, type: !14)
!44 = distinct !DILexicalBlock(scope: !36, file: !1, line: 10, column: 2)
!45 = !DILocation(line: 10, column: 11, scope: !44)
!46 = !DILocation(line: 10, column: 7, scope: !44)
!47 = !DILocation(line: 10, column: 18, scope: !48)
!48 = distinct !DILexicalBlock(scope: !44, file: !1, line: 10, column: 2)
!49 = !DILocation(line: 10, column: 22, scope: !48)
!50 = !DILocation(line: 10, column: 24, scope: !48)
!51 = !DILocation(line: 10, column: 20, scope: !48)
!52 = !DILocation(line: 10, column: 2, scope: !44)
!53 = !DILocalVariable(name: "j", scope: !54, file: !1, line: 11, type: !14)
!54 = distinct !DILexicalBlock(scope: !55, file: !1, line: 11, column: 3)
!55 = distinct !DILexicalBlock(scope: !48, file: !1, line: 10, column: 34)
!56 = !DILocation(line: 11, column: 12, scope: !54)
!57 = !DILocation(line: 11, column: 8, scope: !54)
!58 = !DILocation(line: 11, column: 19, scope: !59)
!59 = distinct !DILexicalBlock(scope: !54, file: !1, line: 11, column: 3)
!60 = !DILocation(line: 11, column: 23, scope: !59)
!61 = !DILocation(line: 11, column: 27, scope: !59)
!62 = !DILocation(line: 11, column: 25, scope: !59)
!63 = !DILocation(line: 11, column: 29, scope: !59)
!64 = !DILocation(line: 11, column: 21, scope: !59)
!65 = !DILocation(line: 11, column: 3, scope: !54)
!66 = !DILocation(line: 12, column: 8, scope: !67)
!67 = distinct !DILexicalBlock(scope: !68, file: !1, line: 12, column: 8)
!68 = distinct !DILexicalBlock(scope: !59, file: !1, line: 11, column: 39)
!69 = !DILocation(line: 12, column: 12, scope: !67)
!70 = !DILocation(line: 12, column: 17, scope: !67)
!71 = !DILocation(line: 12, column: 21, scope: !67)
!72 = !DILocation(line: 12, column: 23, scope: !67)
!73 = !DILocation(line: 12, column: 15, scope: !67)
!74 = !DILocation(line: 12, column: 8, scope: !68)
!75 = !DILocation(line: 13, column: 10, scope: !76)
!76 = distinct !DILexicalBlock(scope: !67, file: !1, line: 12, column: 29)
!77 = !DILocation(line: 13, column: 15, scope: !76)
!78 = !DILocation(line: 13, column: 18, scope: !76)
!79 = !DILocation(line: 13, column: 20, scope: !76)
!80 = !DILocation(line: 13, column: 5, scope: !76)
!81 = !DILocation(line: 14, column: 4, scope: !76)
!82 = !DILocation(line: 15, column: 3, scope: !68)
!83 = !DILocation(line: 11, column: 35, scope: !59)
!84 = !DILocation(line: 11, column: 3, scope: !59)
!85 = distinct !{!85, !65, !86, !87}
!86 = !DILocation(line: 15, column: 3, scope: !54)
!87 = !{!"llvm.loop.mustprogress"}
!88 = !DILocation(line: 16, column: 2, scope: !55)
!89 = !DILocation(line: 10, column: 30, scope: !48)
!90 = !DILocation(line: 10, column: 2, scope: !48)
!91 = distinct !{!91, !52, !92, !87}
!92 = !DILocation(line: 16, column: 2, scope: !44)
!93 = !DILocation(line: 17, column: 1, scope: !36)
!94 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 19, type: !95, scopeLine: 19, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !15)
!95 = !DISubroutineType(types: !96)
!96 = !{!14, !14, !97}
!97 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !98, size: 64)
!98 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !99, size: 64)
!99 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!100 = !DILocalVariable(name: "argc", arg: 1, scope: !94, file: !1, line: 19, type: !14)
!101 = !DILocation(line: 19, column: 15, scope: !94)
!102 = !DILocalVariable(name: "argv", arg: 2, scope: !94, file: !1, line: 19, type: !97)
!103 = !DILocation(line: 19, column: 27, scope: !94)
!104 = !DILocalVariable(name: "arr", scope: !94, file: !1, line: 20, type: !105)
!105 = !DICompositeType(tag: DW_TAG_array_type, baseType: !14, size: 128, elements: !106)
!106 = !{!107}
!107 = !DISubrange(count: 4)
!108 = !DILocation(line: 20, column: 6, scope: !94)
!109 = !DILocation(line: 21, column: 13, scope: !94)
!110 = !DILocation(line: 21, column: 2, scope: !94)
!111 = !DILocation(line: 22, column: 13, scope: !94)
!112 = !DILocation(line: 22, column: 9, scope: !94)
!113 = !DILocation(line: 22, column: 2, scope: !94)
