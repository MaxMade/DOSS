; ModuleID = 'main_strlen/test.c'
source_filename = "main_strlen/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.str = private unnamed_addr constant [4 x i8] c"123\00", align 1, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !17 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !24, metadata !DIExpression()), !dbg !25
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !26, metadata !DIExpression()), !dbg !27
  %6 = call i32 @strlen(ptr noundef @.str), !dbg !28
  ret i32 %6, !dbg !29
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @strlen(ptr noundef %0) #0 !dbg !30 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !35, metadata !DIExpression()), !dbg !36
  call void @llvm.dbg.declare(metadata ptr %3, metadata !37, metadata !DIExpression()), !dbg !38
  store i32 0, ptr %3, align 4, !dbg !38
  br label %4, !dbg !39

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8, !dbg !40
  %6 = load i8, ptr %5, align 1, !dbg !41
  %7 = sext i8 %6 to i32, !dbg !41
  %8 = icmp ne i32 %7, 0, !dbg !42
  br i1 %8, label %9, label %14, !dbg !39

9:                                                ; preds = %4
  %10 = load i32, ptr %3, align 4, !dbg !43
  %11 = add nsw i32 %10, 1, !dbg !43
  store i32 %11, ptr %3, align 4, !dbg !43
  %12 = load ptr, ptr %2, align 8, !dbg !45
  %13 = getelementptr inbounds i8, ptr %12, i32 1, !dbg !45
  store ptr %13, ptr %2, align 8, !dbg !45
  br label %4, !dbg !39, !llvm.loop !46

14:                                               ; preds = %4
  %15 = load i32, ptr %3, align 4, !dbg !49
  ret i32 %15, !dbg !50
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!7}
!llvm.module.flags = !{!9, !10, !11, !12, !13, !14, !15}
!llvm.ident = !{!16}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 12, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "main_strlen/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "26dfbc3ba8fa93c53492ccf258a3653d")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 32, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 4)
!7 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !8, splitDebugInlining: false, nameTableKind: None)
!8 = !{!0}
!9 = !{i32 7, !"Dwarf Version", i32 5}
!10 = !{i32 2, !"Debug Info Version", i32 3}
!11 = !{i32 1, !"wchar_size", i32 4}
!12 = !{i32 8, !"PIC Level", i32 2}
!13 = !{i32 7, !"PIE Level", i32 2}
!14 = !{i32 7, !"uwtable", i32 2}
!15 = !{i32 7, !"frame-pointer", i32 2}
!16 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!17 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 10, type: !18, scopeLine: 11, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !7, retainedNodes: !23)
!18 = !DISubroutineType(types: !19)
!19 = !{!20, !20, !21}
!20 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!21 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !22, size: 64)
!22 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!23 = !{}
!24 = !DILocalVariable(name: "argc", arg: 1, scope: !17, file: !2, line: 10, type: !20)
!25 = !DILocation(line: 10, column: 15, scope: !17)
!26 = !DILocalVariable(name: "argv", arg: 2, scope: !17, file: !2, line: 10, type: !21)
!27 = !DILocation(line: 10, column: 27, scope: !17)
!28 = !DILocation(line: 12, column: 9, scope: !17)
!29 = !DILocation(line: 12, column: 2, scope: !17)
!30 = distinct !DISubprogram(name: "strlen", scope: !2, file: !2, line: 1, type: !31, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !7, retainedNodes: !23)
!31 = !DISubroutineType(types: !32)
!32 = !{!20, !33}
!33 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !34, size: 64)
!34 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!35 = !DILocalVariable(name: "str", arg: 1, scope: !30, file: !2, line: 1, type: !33)
!36 = !DILocation(line: 1, column: 31, scope: !30)
!37 = !DILocalVariable(name: "len", scope: !30, file: !2, line: 2, type: !20)
!38 = !DILocation(line: 2, column: 6, scope: !30)
!39 = !DILocation(line: 3, column: 2, scope: !30)
!40 = !DILocation(line: 3, column: 10, scope: !30)
!41 = !DILocation(line: 3, column: 9, scope: !30)
!42 = !DILocation(line: 3, column: 14, scope: !30)
!43 = !DILocation(line: 4, column: 6, scope: !44)
!44 = distinct !DILexicalBlock(scope: !30, file: !2, line: 3, column: 23)
!45 = !DILocation(line: 5, column: 6, scope: !44)
!46 = distinct !{!46, !39, !47, !48}
!47 = !DILocation(line: 6, column: 2, scope: !30)
!48 = !{!"llvm.loop.mustprogress"}
!49 = !DILocation(line: 7, column: 9, scope: !30)
!50 = !DILocation(line: 7, column: 2, scope: !30)
