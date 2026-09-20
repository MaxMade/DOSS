; ModuleID = 'main_ret_ce_cast/test.c'
source_filename = "main_ret_ce_cast/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @return_ptr() #0 !dbg !15 {
  ret ptr inttoptr (i64 1 to ptr), !dbg !18
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !19 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !27, metadata !DIExpression()), !dbg !28
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !29, metadata !DIExpression()), !dbg !30
  call void @llvm.dbg.declare(metadata ptr %6, metadata !31, metadata !DIExpression()), !dbg !32
  %7 = call ptr @return_ptr(), !dbg !33
  store ptr %7, ptr %6, align 8, !dbg !32
  %8 = load ptr, ptr %6, align 8, !dbg !34
  %9 = icmp ne ptr %8, null, !dbg !36
  br i1 %9, label %10, label %11, !dbg !37

10:                                               ; preds = %2
  store i32 1, ptr %3, align 4, !dbg !38
  br label %12, !dbg !38

11:                                               ; preds = %2
  store i32 0, ptr %3, align 4, !dbg !40
  br label %12, !dbg !40

12:                                               ; preds = %11, %10
  %13 = load i32, ptr %3, align 4, !dbg !41
  ret i32 %13, !dbg !41
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!7, !8, !9, !10, !11, !12, !13}
!llvm.ident = !{!14}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !2, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_ret_ce_cast/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "e127123ce2165a1a33f2b1dfb07463fb")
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
!15 = distinct !DISubprogram(name: "return_ptr", scope: !1, file: !1, line: 4, type: !16, scopeLine: 4, spFlags: DISPFlagDefinition, unit: !0)
!16 = !DISubroutineType(types: !17)
!17 = !{!3}
!18 = !DILocation(line: 5, column: 2, scope: !15)
!19 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 8, type: !20, scopeLine: 9, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !26)
!20 = !DISubroutineType(types: !21)
!21 = !{!22, !22, !23}
!22 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!23 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !24, size: 64)
!24 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !25, size: 64)
!25 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!26 = !{}
!27 = !DILocalVariable(name: "argc", arg: 1, scope: !19, file: !1, line: 8, type: !22)
!28 = !DILocation(line: 8, column: 15, scope: !19)
!29 = !DILocalVariable(name: "argv", arg: 2, scope: !19, file: !1, line: 8, type: !23)
!30 = !DILocation(line: 8, column: 27, scope: !19)
!31 = !DILocalVariable(name: "test", scope: !19, file: !1, line: 10, type: !3)
!32 = !DILocation(line: 10, column: 8, scope: !19)
!33 = !DILocation(line: 10, column: 15, scope: !19)
!34 = !DILocation(line: 11, column: 6, scope: !35)
!35 = distinct !DILexicalBlock(scope: !19, file: !1, line: 11, column: 6)
!36 = !DILocation(line: 11, column: 11, scope: !35)
!37 = !DILocation(line: 11, column: 6, scope: !19)
!38 = !DILocation(line: 12, column: 3, scope: !39)
!39 = distinct !DILexicalBlock(scope: !35, file: !1, line: 11, column: 20)
!40 = !DILocation(line: 15, column: 2, scope: !19)
!41 = !DILocation(line: 16, column: 1, scope: !19)
