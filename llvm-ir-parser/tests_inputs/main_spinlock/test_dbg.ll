; ModuleID = 'main_spinlock/test.c'
source_filename = "main_spinlock/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @lock(ptr noundef %0) #0 !dbg !10 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !18, metadata !DIExpression()), !dbg !19
  br label %3, !dbg !20

3:                                                ; preds = %8, %1
  %4 = load ptr, ptr %2, align 8, !dbg !21
  %5 = cmpxchg ptr %4, i32 0, i32 1 seq_cst seq_cst, align 4, !dbg !22
  %6 = extractvalue { i32, i1 } %5, 1, !dbg !22
  %7 = xor i1 %6, true, !dbg !23
  br i1 %7, label %8, label %9, !dbg !20

8:                                                ; preds = %3
  br label %3, !dbg !20, !llvm.loop !24

9:                                                ; preds = %3
  ret void, !dbg !27
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @unlock(ptr noundef %0) #0 !dbg !28 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !29, metadata !DIExpression()), !dbg !30
  %3 = load ptr, ptr %2, align 8, !dbg !31
  store volatile i32 0, ptr %3, align 4, !dbg !32
  ret void, !dbg !33
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !34 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !40, metadata !DIExpression()), !dbg !41
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !42, metadata !DIExpression()), !dbg !43
  call void @llvm.dbg.declare(metadata ptr %6, metadata !44, metadata !DIExpression()), !dbg !45
  store i32 0, ptr %6, align 4, !dbg !45
  call void @llvm.dbg.declare(metadata ptr %7, metadata !46, metadata !DIExpression()), !dbg !47
  store volatile i32 0, ptr %7, align 4, !dbg !47
  call void @lock(ptr noundef %7), !dbg !48
  %8 = load i32, ptr %6, align 4, !dbg !49
  %9 = add nsw i32 %8, 1, !dbg !49
  store i32 %9, ptr %6, align 4, !dbg !49
  call void @unlock(ptr noundef %7), !dbg !50
  %10 = load i32, ptr %6, align 4, !dbg !51
  ret i32 %10, !dbg !52
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_spinlock/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "ecc841cedafcf69ca31acaaff6ac3bd3")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "lock", scope: !1, file: !1, line: 3, type: !11, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{null, !13}
!13 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !14, size: 64)
!14 = !DIDerivedType(tag: DW_TAG_typedef, name: "lock_t", file: !1, line: 1, baseType: !15)
!15 = !DIDerivedType(tag: DW_TAG_volatile_type, baseType: !16)
!16 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!17 = !{}
!18 = !DILocalVariable(name: "lock", arg: 1, scope: !10, file: !1, line: 3, type: !13)
!19 = !DILocation(line: 3, column: 19, scope: !10)
!20 = !DILocation(line: 4, column: 2, scope: !10)
!21 = !DILocation(line: 4, column: 40, scope: !10)
!22 = !DILocation(line: 4, column: 11, scope: !10)
!23 = !DILocation(line: 4, column: 9, scope: !10)
!24 = distinct !{!24, !20, !25, !26}
!25 = !DILocation(line: 4, column: 52, scope: !10)
!26 = !{!"llvm.loop.mustprogress"}
!27 = !DILocation(line: 5, column: 1, scope: !10)
!28 = distinct !DISubprogram(name: "unlock", scope: !1, file: !1, line: 7, type: !11, scopeLine: 7, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!29 = !DILocalVariable(name: "lock", arg: 1, scope: !28, file: !1, line: 7, type: !13)
!30 = !DILocation(line: 7, column: 21, scope: !28)
!31 = !DILocation(line: 8, column: 3, scope: !28)
!32 = !DILocation(line: 8, column: 8, scope: !28)
!33 = !DILocation(line: 9, column: 1, scope: !28)
!34 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 11, type: !35, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!35 = !DISubroutineType(types: !36)
!36 = !{!16, !16, !37}
!37 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !38, size: 64)
!38 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !39, size: 64)
!39 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!40 = !DILocalVariable(name: "argc", arg: 1, scope: !34, file: !1, line: 11, type: !16)
!41 = !DILocation(line: 11, column: 15, scope: !34)
!42 = !DILocalVariable(name: "argv", arg: 2, scope: !34, file: !1, line: 11, type: !37)
!43 = !DILocation(line: 11, column: 27, scope: !34)
!44 = !DILocalVariable(name: "test", scope: !34, file: !1, line: 13, type: !16)
!45 = !DILocation(line: 13, column: 6, scope: !34)
!46 = !DILocalVariable(name: "l", scope: !34, file: !1, line: 14, type: !14)
!47 = !DILocation(line: 14, column: 9, scope: !34)
!48 = !DILocation(line: 16, column: 2, scope: !34)
!49 = !DILocation(line: 17, column: 6, scope: !34)
!50 = !DILocation(line: 18, column: 2, scope: !34)
!51 = !DILocation(line: 20, column: 9, scope: !34)
!52 = !DILocation(line: 20, column: 2, scope: !34)
