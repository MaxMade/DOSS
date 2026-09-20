; ModuleID = 'main_recursive_add/test.c'
source_filename = "main_recursive_add/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @add(i32 noundef %0, i32 noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !15, metadata !DIExpression()), !dbg !16
  store i32 %1, ptr %5, align 4
  call void @llvm.dbg.declare(metadata ptr %5, metadata !17, metadata !DIExpression()), !dbg !18
  %6 = load i32, ptr %5, align 4, !dbg !19
  %7 = icmp eq i32 %6, 0, !dbg !21
  br i1 %7, label %8, label %10, !dbg !22

8:                                                ; preds = %2
  %9 = load i32, ptr %4, align 4, !dbg !23
  store i32 %9, ptr %3, align 4, !dbg !25
  br label %16, !dbg !25

10:                                               ; preds = %2
  %11 = load i32, ptr %4, align 4, !dbg !26
  %12 = add nsw i32 %11, 1, !dbg !27
  %13 = load i32, ptr %5, align 4, !dbg !28
  %14 = sub nsw i32 %13, 1, !dbg !29
  %15 = call i32 @add(i32 noundef %12, i32 noundef %14), !dbg !30
  store i32 %15, ptr %3, align 4, !dbg !31
  br label %16, !dbg !31

16:                                               ; preds = %10, %8
  %17 = load i32, ptr %3, align 4, !dbg !32
  ret i32 %17, !dbg !32
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !33 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !39, metadata !DIExpression()), !dbg !40
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !41, metadata !DIExpression()), !dbg !42
  %6 = call i32 @add(i32 noundef 42, i32 noundef 24), !dbg !43
  ret i32 %6, !dbg !44
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_recursive_add/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "dece0b3c634c0203cec46272da7f8d5e")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "add", scope: !1, file: !1, line: 1, type: !11, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !13}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !{}
!15 = !DILocalVariable(name: "a", arg: 1, scope: !10, file: !1, line: 1, type: !13)
!16 = !DILocation(line: 1, column: 13, scope: !10)
!17 = !DILocalVariable(name: "b", arg: 2, scope: !10, file: !1, line: 1, type: !13)
!18 = !DILocation(line: 1, column: 20, scope: !10)
!19 = !DILocation(line: 2, column: 6, scope: !20)
!20 = distinct !DILexicalBlock(scope: !10, file: !1, line: 2, column: 6)
!21 = !DILocation(line: 2, column: 8, scope: !20)
!22 = !DILocation(line: 2, column: 6, scope: !10)
!23 = !DILocation(line: 3, column: 10, scope: !24)
!24 = distinct !DILexicalBlock(scope: !20, file: !1, line: 2, column: 14)
!25 = !DILocation(line: 3, column: 3, scope: !24)
!26 = !DILocation(line: 6, column: 13, scope: !10)
!27 = !DILocation(line: 6, column: 15, scope: !10)
!28 = !DILocation(line: 6, column: 20, scope: !10)
!29 = !DILocation(line: 6, column: 22, scope: !10)
!30 = !DILocation(line: 6, column: 9, scope: !10)
!31 = !DILocation(line: 6, column: 2, scope: !10)
!32 = !DILocation(line: 7, column: 1, scope: !10)
!33 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 9, type: !34, scopeLine: 10, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!34 = !DISubroutineType(types: !35)
!35 = !{!13, !13, !36}
!36 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !37, size: 64)
!37 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !38, size: 64)
!38 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!39 = !DILocalVariable(name: "argc", arg: 1, scope: !33, file: !1, line: 9, type: !13)
!40 = !DILocation(line: 9, column: 15, scope: !33)
!41 = !DILocalVariable(name: "argv", arg: 2, scope: !33, file: !1, line: 9, type: !36)
!42 = !DILocation(line: 9, column: 27, scope: !33)
!43 = !DILocation(line: 11, column: 9, scope: !33)
!44 = !DILocation(line: 11, column: 2, scope: !33)
