; ModuleID = 'intrinsic_memcpy/test.c'
source_filename = "intrinsic_memcpy/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.arr = private unnamed_addr constant [10 x i32] [i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7, i32 8, i32 9, i32 10], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [10 x i32], align 16
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !26
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.arr, i64 40, i1 false), !dbg !26
  call void @llvm.dbg.declare(metadata ptr %7, metadata !27, metadata !DIExpression()), !dbg !28
  store i32 0, ptr %7, align 4, !dbg !28
  call void @llvm.dbg.declare(metadata ptr %8, metadata !29, metadata !DIExpression()), !dbg !31
  store i32 0, ptr %8, align 4, !dbg !31
  br label %9, !dbg !32

9:                                                ; preds = %20, %2
  %10 = load i32, ptr %8, align 4, !dbg !33
  %11 = sext i32 %10 to i64, !dbg !33
  %12 = icmp ult i64 %11, 10, !dbg !35
  br i1 %12, label %13, label %23, !dbg !36

13:                                               ; preds = %9
  %14 = load i32, ptr %8, align 4, !dbg !37
  %15 = sext i32 %14 to i64, !dbg !39
  %16 = getelementptr inbounds [10 x i32], ptr %6, i64 0, i64 %15, !dbg !39
  %17 = load i32, ptr %16, align 4, !dbg !39
  %18 = load i32, ptr %7, align 4, !dbg !40
  %19 = add nsw i32 %18, %17, !dbg !40
  store i32 %19, ptr %7, align 4, !dbg !40
  br label %20, !dbg !41

20:                                               ; preds = %13
  %21 = load i32, ptr %8, align 4, !dbg !42
  %22 = add nsw i32 %21, 1, !dbg !42
  store i32 %22, ptr %8, align 4, !dbg !42
  br label %9, !dbg !43, !llvm.loop !44

23:                                               ; preds = %9
  %24 = load i32, ptr %7, align 4, !dbg !47
  ret i32 %24, !dbg !48
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "intrinsic_memcpy/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "4dd1ce7fbfc177ae7c6fa836807a7de4")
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
!22 = !DILocalVariable(name: "arr", scope: !10, file: !1, line: 3, type: !23)
!23 = !DICompositeType(tag: DW_TAG_array_type, baseType: !13, size: 320, elements: !24)
!24 = !{!25}
!25 = !DISubrange(count: 10)
!26 = !DILocation(line: 3, column: 6, scope: !10)
!27 = !DILocalVariable(name: "sum", scope: !10, file: !1, line: 4, type: !13)
!28 = !DILocation(line: 4, column: 6, scope: !10)
!29 = !DILocalVariable(name: "i", scope: !30, file: !1, line: 5, type: !13)
!30 = distinct !DILexicalBlock(scope: !10, file: !1, line: 5, column: 2)
!31 = !DILocation(line: 5, column: 11, scope: !30)
!32 = !DILocation(line: 5, column: 7, scope: !30)
!33 = !DILocation(line: 5, column: 18, scope: !34)
!34 = distinct !DILexicalBlock(scope: !30, file: !1, line: 5, column: 2)
!35 = !DILocation(line: 5, column: 20, scope: !34)
!36 = !DILocation(line: 5, column: 2, scope: !30)
!37 = !DILocation(line: 6, column: 14, scope: !38)
!38 = distinct !DILexicalBlock(scope: !34, file: !1, line: 5, column: 71)
!39 = !DILocation(line: 6, column: 10, scope: !38)
!40 = !DILocation(line: 6, column: 7, scope: !38)
!41 = !DILocation(line: 7, column: 2, scope: !38)
!42 = !DILocation(line: 5, column: 67, scope: !34)
!43 = !DILocation(line: 5, column: 2, scope: !34)
!44 = distinct !{!44, !36, !45, !46}
!45 = !DILocation(line: 7, column: 2, scope: !30)
!46 = !{!"llvm.loop.mustprogress"}
!47 = !DILocation(line: 8, column: 9, scope: !10)
!48 = !DILocation(line: 8, column: 2, scope: !10)
