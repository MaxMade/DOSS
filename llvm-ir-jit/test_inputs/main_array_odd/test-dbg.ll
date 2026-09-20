; ModuleID = 'main_array_odd/test.c'
source_filename = "main_array_odd/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.coordinates = type { i32, i32, i32 }

@cube = dso_local global [8 x %struct.coordinates] zeroinitializer, align 16, !dbg !0
@.str = private unnamed_addr constant [12 x i8] c"(%d,%d,%d)\0A\00", align 1, !dbg !5

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !28 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !34, metadata !DIExpression()), !dbg !35
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !36, metadata !DIExpression()), !dbg !37
  call void @llvm.dbg.declare(metadata ptr %6, metadata !38, metadata !DIExpression()), !dbg !39
  store i32 0, ptr %6, align 4, !dbg !39
  call void @llvm.dbg.declare(metadata ptr %7, metadata !40, metadata !DIExpression()), !dbg !42
  store i32 0, ptr %7, align 4, !dbg !42
  br label %11, !dbg !43

11:                                               ; preds = %48, %2
  %12 = load i32, ptr %7, align 4, !dbg !44
  %13 = icmp slt i32 %12, 2, !dbg !46
  br i1 %13, label %14, label %51, !dbg !47

14:                                               ; preds = %11
  call void @llvm.dbg.declare(metadata ptr %8, metadata !48, metadata !DIExpression()), !dbg !51
  store i32 0, ptr %8, align 4, !dbg !51
  br label %15, !dbg !52

15:                                               ; preds = %44, %14
  %16 = load i32, ptr %8, align 4, !dbg !53
  %17 = icmp slt i32 %16, 2, !dbg !55
  br i1 %17, label %18, label %47, !dbg !56

18:                                               ; preds = %15
  call void @llvm.dbg.declare(metadata ptr %9, metadata !57, metadata !DIExpression()), !dbg !60
  store i32 0, ptr %9, align 4, !dbg !60
  br label %19, !dbg !61

19:                                               ; preds = %40, %18
  %20 = load i32, ptr %9, align 4, !dbg !62
  %21 = icmp slt i32 %20, 2, !dbg !64
  br i1 %21, label %22, label %43, !dbg !65

22:                                               ; preds = %19
  %23 = load i32, ptr %7, align 4, !dbg !66
  %24 = load i32, ptr %6, align 4, !dbg !68
  %25 = sext i32 %24 to i64, !dbg !69
  %26 = getelementptr inbounds [8 x %struct.coordinates], ptr @cube, i64 0, i64 %25, !dbg !69
  %27 = getelementptr inbounds %struct.coordinates, ptr %26, i32 0, i32 0, !dbg !70
  store i32 %23, ptr %27, align 4, !dbg !71
  %28 = load i32, ptr %8, align 4, !dbg !72
  %29 = load i32, ptr %6, align 4, !dbg !73
  %30 = sext i32 %29 to i64, !dbg !74
  %31 = getelementptr inbounds [8 x %struct.coordinates], ptr @cube, i64 0, i64 %30, !dbg !74
  %32 = getelementptr inbounds %struct.coordinates, ptr %31, i32 0, i32 1, !dbg !75
  store i32 %28, ptr %32, align 4, !dbg !76
  %33 = load i32, ptr %9, align 4, !dbg !77
  %34 = load i32, ptr %6, align 4, !dbg !78
  %35 = sext i32 %34 to i64, !dbg !79
  %36 = getelementptr inbounds [8 x %struct.coordinates], ptr @cube, i64 0, i64 %35, !dbg !79
  %37 = getelementptr inbounds %struct.coordinates, ptr %36, i32 0, i32 2, !dbg !80
  store i32 %33, ptr %37, align 4, !dbg !81
  %38 = load i32, ptr %6, align 4, !dbg !82
  %39 = add nsw i32 %38, 1, !dbg !82
  store i32 %39, ptr %6, align 4, !dbg !82
  br label %40, !dbg !83

40:                                               ; preds = %22
  %41 = load i32, ptr %9, align 4, !dbg !84
  %42 = add nsw i32 %41, 1, !dbg !84
  store i32 %42, ptr %9, align 4, !dbg !84
  br label %19, !dbg !85, !llvm.loop !86

43:                                               ; preds = %19
  br label %44, !dbg !89

44:                                               ; preds = %43
  %45 = load i32, ptr %8, align 4, !dbg !90
  %46 = add nsw i32 %45, 1, !dbg !90
  store i32 %46, ptr %8, align 4, !dbg !90
  br label %15, !dbg !91, !llvm.loop !92

47:                                               ; preds = %15
  br label %48, !dbg !94

48:                                               ; preds = %47
  %49 = load i32, ptr %7, align 4, !dbg !95
  %50 = add nsw i32 %49, 1, !dbg !95
  store i32 %50, ptr %7, align 4, !dbg !95
  br label %11, !dbg !96, !llvm.loop !97

51:                                               ; preds = %11
  call void @llvm.dbg.declare(metadata ptr %10, metadata !99, metadata !DIExpression()), !dbg !101
  store i32 0, ptr %10, align 4, !dbg !101
  br label %52, !dbg !102

52:                                               ; preds = %73, %51
  %53 = load i32, ptr %10, align 4, !dbg !103
  %54 = sext i32 %53 to i64, !dbg !103
  %55 = icmp ult i64 %54, 8, !dbg !105
  br i1 %55, label %56, label %76, !dbg !106

56:                                               ; preds = %52
  %57 = load i32, ptr %10, align 4, !dbg !107
  %58 = sext i32 %57 to i64, !dbg !109
  %59 = getelementptr inbounds [8 x %struct.coordinates], ptr @cube, i64 0, i64 %58, !dbg !109
  %60 = getelementptr inbounds %struct.coordinates, ptr %59, i32 0, i32 0, !dbg !110
  %61 = load i32, ptr %60, align 4, !dbg !110
  %62 = load i32, ptr %10, align 4, !dbg !111
  %63 = sext i32 %62 to i64, !dbg !112
  %64 = getelementptr inbounds [8 x %struct.coordinates], ptr @cube, i64 0, i64 %63, !dbg !112
  %65 = getelementptr inbounds %struct.coordinates, ptr %64, i32 0, i32 1, !dbg !113
  %66 = load i32, ptr %65, align 4, !dbg !113
  %67 = load i32, ptr %10, align 4, !dbg !114
  %68 = sext i32 %67 to i64, !dbg !115
  %69 = getelementptr inbounds [8 x %struct.coordinates], ptr @cube, i64 0, i64 %68, !dbg !115
  %70 = getelementptr inbounds %struct.coordinates, ptr %69, i32 0, i32 2, !dbg !116
  %71 = load i32, ptr %70, align 4, !dbg !116
  %72 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %61, i32 noundef %66, i32 noundef %71), !dbg !117
  br label %73, !dbg !118

73:                                               ; preds = %56
  %74 = load i32, ptr %10, align 4, !dbg !119
  %75 = add nsw i32 %74, 1, !dbg !119
  store i32 %75, ptr %10, align 4, !dbg !119
  br label %52, !dbg !120, !llvm.loop !121

76:                                               ; preds = %52
  ret i32 0, !dbg !123
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

declare i32 @printf(ptr noundef, ...) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!20, !21, !22, !23, !24, !25, !26}
!llvm.ident = !{!27}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "cube", scope: !2, file: !3, line: 9, type: !11, isLocal: false, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !4, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "main_array_odd/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "5a9ea6242710df0b45c4e01eef43cf41")
!4 = !{!5, !0}
!5 = !DIGlobalVariableExpression(var: !6, expr: !DIExpression())
!6 = distinct !DIGlobalVariable(scope: null, file: !3, line: 26, type: !7, isLocal: true, isDefinition: true)
!7 = !DICompositeType(tag: DW_TAG_array_type, baseType: !8, size: 96, elements: !9)
!8 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!9 = !{!10}
!10 = !DISubrange(count: 12)
!11 = !DICompositeType(tag: DW_TAG_array_type, baseType: !12, size: 768, elements: !18)
!12 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "coordinates", file: !3, line: 3, size: 96, elements: !13)
!13 = !{!14, !16, !17}
!14 = !DIDerivedType(tag: DW_TAG_member, name: "x", scope: !12, file: !3, line: 4, baseType: !15, size: 32)
!15 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!16 = !DIDerivedType(tag: DW_TAG_member, name: "y", scope: !12, file: !3, line: 5, baseType: !15, size: 32, offset: 32)
!17 = !DIDerivedType(tag: DW_TAG_member, name: "z", scope: !12, file: !3, line: 6, baseType: !15, size: 32, offset: 64)
!18 = !{!19}
!19 = !DISubrange(count: 8)
!20 = !{i32 7, !"Dwarf Version", i32 5}
!21 = !{i32 2, !"Debug Info Version", i32 3}
!22 = !{i32 1, !"wchar_size", i32 4}
!23 = !{i32 8, !"PIC Level", i32 2}
!24 = !{i32 7, !"PIE Level", i32 2}
!25 = !{i32 7, !"uwtable", i32 2}
!26 = !{i32 7, !"frame-pointer", i32 2}
!27 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!28 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 11, type: !29, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !33)
!29 = !DISubroutineType(types: !30)
!30 = !{!15, !15, !31}
!31 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !32, size: 64)
!32 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !8, size: 64)
!33 = !{}
!34 = !DILocalVariable(name: "argc", arg: 1, scope: !28, file: !3, line: 11, type: !15)
!35 = !DILocation(line: 11, column: 15, scope: !28)
!36 = !DILocalVariable(name: "argv", arg: 2, scope: !28, file: !3, line: 11, type: !31)
!37 = !DILocation(line: 11, column: 27, scope: !28)
!38 = !DILocalVariable(name: "index", scope: !28, file: !3, line: 13, type: !15)
!39 = !DILocation(line: 13, column: 6, scope: !28)
!40 = !DILocalVariable(name: "x", scope: !41, file: !3, line: 14, type: !15)
!41 = distinct !DILexicalBlock(scope: !28, file: !3, line: 14, column: 2)
!42 = !DILocation(line: 14, column: 11, scope: !41)
!43 = !DILocation(line: 14, column: 7, scope: !41)
!44 = !DILocation(line: 14, column: 18, scope: !45)
!45 = distinct !DILexicalBlock(scope: !41, file: !3, line: 14, column: 2)
!46 = !DILocation(line: 14, column: 20, scope: !45)
!47 = !DILocation(line: 14, column: 2, scope: !41)
!48 = !DILocalVariable(name: "y", scope: !49, file: !3, line: 15, type: !15)
!49 = distinct !DILexicalBlock(scope: !50, file: !3, line: 15, column: 3)
!50 = distinct !DILexicalBlock(scope: !45, file: !3, line: 14, column: 30)
!51 = !DILocation(line: 15, column: 12, scope: !49)
!52 = !DILocation(line: 15, column: 8, scope: !49)
!53 = !DILocation(line: 15, column: 19, scope: !54)
!54 = distinct !DILexicalBlock(scope: !49, file: !3, line: 15, column: 3)
!55 = !DILocation(line: 15, column: 21, scope: !54)
!56 = !DILocation(line: 15, column: 3, scope: !49)
!57 = !DILocalVariable(name: "z", scope: !58, file: !3, line: 16, type: !15)
!58 = distinct !DILexicalBlock(scope: !59, file: !3, line: 16, column: 4)
!59 = distinct !DILexicalBlock(scope: !54, file: !3, line: 15, column: 31)
!60 = !DILocation(line: 16, column: 13, scope: !58)
!61 = !DILocation(line: 16, column: 9, scope: !58)
!62 = !DILocation(line: 16, column: 20, scope: !63)
!63 = distinct !DILexicalBlock(scope: !58, file: !3, line: 16, column: 4)
!64 = !DILocation(line: 16, column: 22, scope: !63)
!65 = !DILocation(line: 16, column: 4, scope: !58)
!66 = !DILocation(line: 17, column: 21, scope: !67)
!67 = distinct !DILexicalBlock(scope: !63, file: !3, line: 16, column: 32)
!68 = !DILocation(line: 17, column: 10, scope: !67)
!69 = !DILocation(line: 17, column: 5, scope: !67)
!70 = !DILocation(line: 17, column: 17, scope: !67)
!71 = !DILocation(line: 17, column: 19, scope: !67)
!72 = !DILocation(line: 18, column: 21, scope: !67)
!73 = !DILocation(line: 18, column: 10, scope: !67)
!74 = !DILocation(line: 18, column: 5, scope: !67)
!75 = !DILocation(line: 18, column: 17, scope: !67)
!76 = !DILocation(line: 18, column: 19, scope: !67)
!77 = !DILocation(line: 19, column: 21, scope: !67)
!78 = !DILocation(line: 19, column: 10, scope: !67)
!79 = !DILocation(line: 19, column: 5, scope: !67)
!80 = !DILocation(line: 19, column: 17, scope: !67)
!81 = !DILocation(line: 19, column: 19, scope: !67)
!82 = !DILocation(line: 20, column: 10, scope: !67)
!83 = !DILocation(line: 21, column: 4, scope: !67)
!84 = !DILocation(line: 16, column: 28, scope: !63)
!85 = !DILocation(line: 16, column: 4, scope: !63)
!86 = distinct !{!86, !65, !87, !88}
!87 = !DILocation(line: 21, column: 4, scope: !58)
!88 = !{!"llvm.loop.mustprogress"}
!89 = !DILocation(line: 22, column: 3, scope: !59)
!90 = !DILocation(line: 15, column: 27, scope: !54)
!91 = !DILocation(line: 15, column: 3, scope: !54)
!92 = distinct !{!92, !56, !93, !88}
!93 = !DILocation(line: 22, column: 3, scope: !49)
!94 = !DILocation(line: 23, column: 2, scope: !50)
!95 = !DILocation(line: 14, column: 26, scope: !45)
!96 = !DILocation(line: 14, column: 2, scope: !45)
!97 = distinct !{!97, !47, !98, !88}
!98 = !DILocation(line: 23, column: 2, scope: !41)
!99 = !DILocalVariable(name: "i", scope: !100, file: !3, line: 25, type: !15)
!100 = distinct !DILexicalBlock(scope: !28, file: !3, line: 25, column: 2)
!101 = !DILocation(line: 25, column: 11, scope: !100)
!102 = !DILocation(line: 25, column: 7, scope: !100)
!103 = !DILocation(line: 25, column: 18, scope: !104)
!104 = distinct !DILexicalBlock(scope: !100, file: !3, line: 25, column: 2)
!105 = !DILocation(line: 25, column: 20, scope: !104)
!106 = !DILocation(line: 25, column: 2, scope: !100)
!107 = !DILocation(line: 26, column: 31, scope: !108)
!108 = distinct !DILexicalBlock(scope: !104, file: !3, line: 25, column: 55)
!109 = !DILocation(line: 26, column: 26, scope: !108)
!110 = !DILocation(line: 26, column: 34, scope: !108)
!111 = !DILocation(line: 26, column: 42, scope: !108)
!112 = !DILocation(line: 26, column: 37, scope: !108)
!113 = !DILocation(line: 26, column: 45, scope: !108)
!114 = !DILocation(line: 26, column: 53, scope: !108)
!115 = !DILocation(line: 26, column: 48, scope: !108)
!116 = !DILocation(line: 26, column: 56, scope: !108)
!117 = !DILocation(line: 26, column: 3, scope: !108)
!118 = !DILocation(line: 27, column: 2, scope: !108)
!119 = !DILocation(line: 25, column: 51, scope: !104)
!120 = !DILocation(line: 25, column: 2, scope: !104)
!121 = distinct !{!121, !106, !122, !88}
!122 = !DILocation(line: 27, column: 2, scope: !100)
!123 = !DILocation(line: 29, column: 2, scope: !28)
