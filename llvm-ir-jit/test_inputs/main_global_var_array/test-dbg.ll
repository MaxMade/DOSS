; ModuleID = 'main_global_var_array/test.c'
source_filename = "main_global_var_array/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@foo = dso_local global [4 x i32] [i32 1, i32 2, i32 3, i32 42], align 16, !dbg !0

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
  %6 = load i32, ptr %4, align 4, !dbg !28
  %7 = sext i32 %6 to i64, !dbg !28
  %8 = icmp uge i64 %7, 4, !dbg !30
  br i1 %8, label %9, label %10, !dbg !31

9:                                                ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !32
  br label %15, !dbg !32

10:                                               ; preds = %2
  %11 = load i32, ptr %4, align 4, !dbg !34
  %12 = sext i32 %11 to i64, !dbg !35
  %13 = getelementptr inbounds [4 x i32], ptr @foo, i64 0, i64 %12, !dbg !35
  %14 = load i32, ptr %13, align 4, !dbg !35
  store i32 %14, ptr %3, align 4, !dbg !36
  br label %15, !dbg !36

15:                                               ; preds = %10, %9
  %16 = load i32, ptr %3, align 4, !dbg !37
  ret i32 %16, !dbg !37
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!9, !10, !11, !12, !13, !14, !15}
!llvm.ident = !{!16}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "foo", scope: !2, file: !3, line: 1, type: !5, isLocal: false, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !4, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "main_global_var_array/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "4241ed1ed4d57552aa590f2faf06499f")
!4 = !{!0}
!5 = !DICompositeType(tag: DW_TAG_array_type, baseType: !6, size: 128, elements: !7)
!6 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!7 = !{!8}
!8 = !DISubrange(count: 4)
!9 = !{i32 7, !"Dwarf Version", i32 5}
!10 = !{i32 2, !"Debug Info Version", i32 3}
!11 = !{i32 1, !"wchar_size", i32 4}
!12 = !{i32 8, !"PIC Level", i32 2}
!13 = !{i32 7, !"PIE Level", i32 2}
!14 = !{i32 7, !"uwtable", i32 2}
!15 = !{i32 7, !"frame-pointer", i32 2}
!16 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!17 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 3, type: !18, scopeLine: 4, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !23)
!18 = !DISubroutineType(types: !19)
!19 = !{!6, !6, !20}
!20 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !21, size: 64)
!21 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !22, size: 64)
!22 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!23 = !{}
!24 = !DILocalVariable(name: "argc", arg: 1, scope: !17, file: !3, line: 3, type: !6)
!25 = !DILocation(line: 3, column: 15, scope: !17)
!26 = !DILocalVariable(name: "argv", arg: 2, scope: !17, file: !3, line: 3, type: !20)
!27 = !DILocation(line: 3, column: 27, scope: !17)
!28 = !DILocation(line: 5, column: 6, scope: !29)
!29 = distinct !DILexicalBlock(scope: !17, file: !3, line: 5, column: 6)
!30 = !DILocation(line: 5, column: 11, scope: !29)
!31 = !DILocation(line: 5, column: 6, scope: !17)
!32 = !DILocation(line: 6, column: 3, scope: !33)
!33 = distinct !DILexicalBlock(scope: !29, file: !3, line: 5, column: 42)
!34 = !DILocation(line: 9, column: 13, scope: !17)
!35 = !DILocation(line: 9, column: 9, scope: !17)
!36 = !DILocation(line: 9, column: 2, scope: !17)
!37 = !DILocation(line: 10, column: 1, scope: !17)
