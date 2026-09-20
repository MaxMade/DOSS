; ModuleID = 'main_for_loop/test.c'
source_filename = "main_for_loop/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !23
  store i32 0, ptr %6, align 4, !dbg !23
  call void @llvm.dbg.declare(metadata ptr %7, metadata !24, metadata !DIExpression()), !dbg !26
  store i32 0, ptr %7, align 4, !dbg !26
  br label %8, !dbg !27

8:                                                ; preds = %14, %2
  %9 = load i32, ptr %7, align 4, !dbg !28
  %10 = icmp slt i32 %9, 8, !dbg !30
  br i1 %10, label %11, label %17, !dbg !31

11:                                               ; preds = %8
  %12 = load i32, ptr %6, align 4, !dbg !32
  %13 = add nsw i32 %12, 1, !dbg !32
  store i32 %13, ptr %6, align 4, !dbg !32
  br label %14, !dbg !34

14:                                               ; preds = %11
  %15 = load i32, ptr %7, align 4, !dbg !35
  %16 = add nsw i32 %15, 1, !dbg !35
  store i32 %16, ptr %7, align 4, !dbg !35
  br label %8, !dbg !36, !llvm.loop !37

17:                                               ; preds = %8
  %18 = load i32, ptr %6, align 4, !dbg !40
  ret i32 %18, !dbg !41
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_for_loop/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "e6008da7101d4c6a39b571375d03e544")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 1, type: !11, scopeLine: 2, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 1, type: !13)
!19 = !DILocation(line: 1, column: 15, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 1, type: !14)
!21 = !DILocation(line: 1, column: 27, scope: !10)
!22 = !DILocalVariable(name: "ret", scope: !10, file: !1, line: 3, type: !13)
!23 = !DILocation(line: 3, column: 6, scope: !10)
!24 = !DILocalVariable(name: "i", scope: !25, file: !1, line: 4, type: !13)
!25 = distinct !DILexicalBlock(scope: !10, file: !1, line: 4, column: 2)
!26 = !DILocation(line: 4, column: 11, scope: !25)
!27 = !DILocation(line: 4, column: 7, scope: !25)
!28 = !DILocation(line: 4, column: 18, scope: !29)
!29 = distinct !DILexicalBlock(scope: !25, file: !1, line: 4, column: 2)
!30 = !DILocation(line: 4, column: 20, scope: !29)
!31 = !DILocation(line: 4, column: 2, scope: !25)
!32 = !DILocation(line: 5, column: 6, scope: !33)
!33 = distinct !DILexicalBlock(scope: !29, file: !1, line: 4, column: 30)
!34 = !DILocation(line: 6, column: 2, scope: !33)
!35 = !DILocation(line: 4, column: 26, scope: !29)
!36 = !DILocation(line: 4, column: 2, scope: !29)
!37 = distinct !{!37, !31, !38, !39}
!38 = !DILocation(line: 6, column: 2, scope: !25)
!39 = !{!"llvm.loop.mustprogress"}
!40 = !DILocation(line: 7, column: 9, scope: !10)
!41 = !DILocation(line: 7, column: 2, scope: !10)
