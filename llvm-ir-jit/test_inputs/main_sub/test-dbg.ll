; ModuleID = 'main_sub/test.c'
source_filename = "main_sub/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !13 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !20, metadata !DIExpression()), !dbg !21
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !22, metadata !DIExpression()), !dbg !23
  call void @llvm.dbg.declare(metadata ptr %6, metadata !24, metadata !DIExpression()), !dbg !25
  %10 = load i32, ptr %4, align 4, !dbg !26
  store i32 %10, ptr %6, align 4, !dbg !25
  call void @llvm.dbg.declare(metadata ptr %7, metadata !27, metadata !DIExpression()), !dbg !28
  %11 = load i32, ptr %4, align 4, !dbg !29
  store i32 %11, ptr %7, align 4, !dbg !28
  call void @llvm.dbg.declare(metadata ptr %8, metadata !30, metadata !DIExpression()), !dbg !31
  store i32 42, ptr %8, align 4, !dbg !31
  %12 = load i32, ptr %6, align 4, !dbg !32
  %13 = load i32, ptr %8, align 4, !dbg !33
  %14 = sub nsw i32 %13, %12, !dbg !33
  store i32 %14, ptr %8, align 4, !dbg !33
  call void @llvm.dbg.declare(metadata ptr %9, metadata !34, metadata !DIExpression()), !dbg !35
  store i32 42, ptr %9, align 4, !dbg !35
  %15 = load i32, ptr %7, align 4, !dbg !36
  %16 = load i32, ptr %9, align 4, !dbg !37
  %17 = sub i32 %16, %15, !dbg !37
  store i32 %17, ptr %9, align 4, !dbg !37
  %18 = load i32, ptr %8, align 4, !dbg !38
  %19 = load i32, ptr %9, align 4, !dbg !39
  %20 = add nsw i32 %18, %19, !dbg !40
  ret i32 %20, !dbg !41
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!5, !6, !7, !8, !9, !10, !11}
!llvm.ident = !{!12}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !2, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_sub/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "5bc5c1b218522dc3d5f4d9ad008bab1b")
!2 = !{!3, !4}
!3 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!4 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!5 = !{i32 7, !"Dwarf Version", i32 5}
!6 = !{i32 2, !"Debug Info Version", i32 3}
!7 = !{i32 1, !"wchar_size", i32 4}
!8 = !{i32 8, !"PIC Level", i32 2}
!9 = !{i32 7, !"PIE Level", i32 2}
!10 = !{i32 7, !"uwtable", i32 2}
!11 = !{i32 7, !"frame-pointer", i32 2}
!12 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!13 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 1, type: !14, scopeLine: 2, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !19)
!14 = !DISubroutineType(types: !15)
!15 = !{!4, !4, !16}
!16 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !17, size: 64)
!17 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !18, size: 64)
!18 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!19 = !{}
!20 = !DILocalVariable(name: "argc", arg: 1, scope: !13, file: !1, line: 1, type: !4)
!21 = !DILocation(line: 1, column: 15, scope: !13)
!22 = !DILocalVariable(name: "argv", arg: 2, scope: !13, file: !1, line: 1, type: !16)
!23 = !DILocation(line: 1, column: 27, scope: !13)
!24 = !DILocalVariable(name: "i_argc", scope: !13, file: !1, line: 3, type: !4)
!25 = !DILocation(line: 3, column: 6, scope: !13)
!26 = !DILocation(line: 3, column: 15, scope: !13)
!27 = !DILocalVariable(name: "u_argc", scope: !13, file: !1, line: 4, type: !3)
!28 = !DILocation(line: 4, column: 15, scope: !13)
!29 = !DILocation(line: 4, column: 39, scope: !13)
!30 = !DILocalVariable(name: "i_val", scope: !13, file: !1, line: 6, type: !4)
!31 = !DILocation(line: 6, column: 6, scope: !13)
!32 = !DILocation(line: 7, column: 11, scope: !13)
!33 = !DILocation(line: 7, column: 8, scope: !13)
!34 = !DILocalVariable(name: "u_val", scope: !13, file: !1, line: 9, type: !3)
!35 = !DILocation(line: 9, column: 15, scope: !13)
!36 = !DILocation(line: 10, column: 11, scope: !13)
!37 = !DILocation(line: 10, column: 8, scope: !13)
!38 = !DILocation(line: 12, column: 9, scope: !13)
!39 = !DILocation(line: 12, column: 23, scope: !13)
!40 = !DILocation(line: 12, column: 15, scope: !13)
!41 = !DILocation(line: 12, column: 2, scope: !13)
