; ModuleID = 'main_array_sum/test.c'
source_filename = "main_array_sum/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.a = private unnamed_addr constant [4 x i32] [i32 1, i32 2, i32 3, i32 4], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca [4 x i32], align 16
  %8 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !23
  store i32 0, ptr %6, align 4, !dbg !23
  call void @llvm.dbg.declare(metadata ptr %7, metadata !24, metadata !DIExpression()), !dbg !28
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %7, ptr align 16 @__const.main.a, i64 16, i1 false), !dbg !28
  call void @llvm.dbg.declare(metadata ptr %8, metadata !29, metadata !DIExpression()), !dbg !32
  store i64 0, ptr %8, align 8, !dbg !32
  br label %9, !dbg !33

9:                                                ; preds = %18, %2
  %10 = load i64, ptr %8, align 8, !dbg !34
  %11 = icmp ult i64 %10, 4, !dbg !36
  br i1 %11, label %12, label %21, !dbg !37

12:                                               ; preds = %9
  %13 = load i64, ptr %8, align 8, !dbg !38
  %14 = getelementptr inbounds [4 x i32], ptr %7, i64 0, i64 %13, !dbg !40
  %15 = load i32, ptr %14, align 4, !dbg !40
  %16 = load i32, ptr %6, align 4, !dbg !41
  %17 = add nsw i32 %16, %15, !dbg !41
  store i32 %17, ptr %6, align 4, !dbg !41
  br label %18, !dbg !42

18:                                               ; preds = %12
  %19 = load i64, ptr %8, align 8, !dbg !43
  %20 = add nsw i64 %19, 1, !dbg !43
  store i64 %20, ptr %8, align 8, !dbg !43
  br label %9, !dbg !44, !llvm.loop !45

21:                                               ; preds = %9
  %22 = load i32, ptr %6, align 4, !dbg !48
  ret i32 %22, !dbg !49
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
!1 = !DIFile(filename: "main_array_sum/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "44aaaa78af353af13a178810768d25a9")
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
!24 = !DILocalVariable(name: "a", scope: !10, file: !1, line: 4, type: !25)
!25 = !DICompositeType(tag: DW_TAG_array_type, baseType: !13, size: 128, elements: !26)
!26 = !{!27}
!27 = !DISubrange(count: 4)
!28 = !DILocation(line: 4, column: 6, scope: !10)
!29 = !DILocalVariable(name: "i", scope: !30, file: !1, line: 5, type: !31)
!30 = distinct !DILexicalBlock(scope: !10, file: !1, line: 5, column: 2)
!31 = !DIBasicType(name: "long", size: 64, encoding: DW_ATE_signed)
!32 = !DILocation(line: 5, column: 12, scope: !30)
!33 = !DILocation(line: 5, column: 7, scope: !30)
!34 = !DILocation(line: 5, column: 19, scope: !35)
!35 = distinct !DILexicalBlock(scope: !30, file: !1, line: 5, column: 2)
!36 = !DILocation(line: 5, column: 21, scope: !35)
!37 = !DILocation(line: 5, column: 2, scope: !30)
!38 = !DILocation(line: 6, column: 12, scope: !39)
!39 = distinct !DILexicalBlock(scope: !35, file: !1, line: 5, column: 54)
!40 = !DILocation(line: 6, column: 10, scope: !39)
!41 = !DILocation(line: 6, column: 7, scope: !39)
!42 = !DILocation(line: 7, column: 2, scope: !39)
!43 = !DILocation(line: 5, column: 50, scope: !35)
!44 = !DILocation(line: 5, column: 2, scope: !35)
!45 = distinct !{!45, !37, !46, !47}
!46 = !DILocation(line: 7, column: 2, scope: !30)
!47 = !{!"llvm.loop.mustprogress"}
!48 = !DILocation(line: 9, column: 9, scope: !10)
!49 = !DILocation(line: 9, column: 2, scope: !10)
