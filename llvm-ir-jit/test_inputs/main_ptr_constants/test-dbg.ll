; ModuleID = 'main_ptr_constants/test.c'
source_filename = "main_ptr_constants/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !15 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !23, metadata !DIExpression()), !dbg !24
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !25, metadata !DIExpression()), !dbg !26
  %6 = load ptr, ptr %5, align 8, !dbg !27
  %7 = getelementptr inbounds ptr, ptr %6, i64 1, !dbg !27
  %8 = load ptr, ptr %7, align 8, !dbg !27
  %9 = icmp eq ptr %8, inttoptr (i64 1 to ptr), !dbg !29
  br i1 %9, label %10, label %11, !dbg !30

10:                                               ; preds = %2
  store i32 1, ptr %3, align 4, !dbg !31
  br label %18, !dbg !31

11:                                               ; preds = %2
  %12 = load ptr, ptr %5, align 8, !dbg !33
  %13 = getelementptr inbounds ptr, ptr %12, i64 1, !dbg !33
  %14 = load ptr, ptr %13, align 8, !dbg !33
  %15 = icmp eq ptr %14, inttoptr (i64 -1 to ptr), !dbg !35
  br i1 %15, label %16, label %17, !dbg !36

16:                                               ; preds = %11
  store i32 -1, ptr %3, align 4, !dbg !37
  br label %18, !dbg !37

17:                                               ; preds = %11
  store i32 0, ptr %3, align 4, !dbg !39
  br label %18, !dbg !39

18:                                               ; preds = %17, %16, %10
  %19 = load i32, ptr %3, align 4, !dbg !40
  ret i32 %19, !dbg !40
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!7, !8, !9, !10, !11, !12, !13}
!llvm.ident = !{!14}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !2, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_ptr_constants/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "c0acd16e5dd81171d8d463355c1d7d5e")
!2 = !{!3, !4}
!3 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!4 = !DIDerivedType(tag: DW_TAG_typedef, name: "uintptr_t", file: !5, line: 83, baseType: !6)
!5 = !DIFile(filename: "/usr/include/stdint.h", directory: "", checksumkind: CSK_MD5, checksum: "271af118c99df098fe315fa3d1c635c4")
!6 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!7 = !{i32 7, !"Dwarf Version", i32 5}
!8 = !{i32 2, !"Debug Info Version", i32 3}
!9 = !{i32 1, !"wchar_size", i32 4}
!10 = !{i32 8, !"PIC Level", i32 2}
!11 = !{i32 7, !"PIE Level", i32 2}
!12 = !{i32 7, !"uwtable", i32 2}
!13 = !{i32 7, !"frame-pointer", i32 2}
!14 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!15 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 2, type: !16, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !22)
!16 = !DISubroutineType(types: !17)
!17 = !{!18, !18, !19}
!18 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!19 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !20, size: 64)
!20 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !21, size: 64)
!21 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!22 = !{}
!23 = !DILocalVariable(name: "argc", arg: 1, scope: !15, file: !1, line: 2, type: !18)
!24 = !DILocation(line: 2, column: 15, scope: !15)
!25 = !DILocalVariable(name: "argv", arg: 2, scope: !15, file: !1, line: 2, type: !19)
!26 = !DILocation(line: 2, column: 27, scope: !15)
!27 = !DILocation(line: 4, column: 6, scope: !28)
!28 = distinct !DILexicalBlock(scope: !15, file: !1, line: 4, column: 6)
!29 = !DILocation(line: 4, column: 14, scope: !28)
!30 = !DILocation(line: 4, column: 6, scope: !15)
!31 = !DILocation(line: 5, column: 3, scope: !32)
!32 = distinct !DILexicalBlock(scope: !28, file: !1, line: 4, column: 41)
!33 = !DILocation(line: 8, column: 6, scope: !34)
!34 = distinct !DILexicalBlock(scope: !15, file: !1, line: 8, column: 6)
!35 = !DILocation(line: 8, column: 14, scope: !34)
!36 = !DILocation(line: 8, column: 6, scope: !15)
!37 = !DILocation(line: 9, column: 3, scope: !38)
!38 = distinct !DILexicalBlock(scope: !34, file: !1, line: 8, column: 42)
!39 = !DILocation(line: 12, column: 2, scope: !15)
!40 = !DILocation(line: 13, column: 1, scope: !15)
