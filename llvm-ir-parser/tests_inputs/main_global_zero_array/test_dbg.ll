; ModuleID = 'main_global_zero_array/test.c'
source_filename = "main_global_zero_array/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@array = internal global [128 x i32] zeroinitializer, align 16, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !17 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !24, metadata !DIExpression()), !dbg !25
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !26, metadata !DIExpression()), !dbg !27
  call void @llvm.dbg.declare(metadata ptr %6, metadata !28, metadata !DIExpression()), !dbg !29
  store i32 0, ptr %6, align 4, !dbg !29
  call void @llvm.dbg.declare(metadata ptr %7, metadata !30, metadata !DIExpression()), !dbg !33
  store i64 0, ptr %7, align 8, !dbg !33
  br label %8, !dbg !34

8:                                                ; preds = %19, %2
  %9 = load i64, ptr %7, align 8, !dbg !35
  %10 = icmp ult i64 %9, 128, !dbg !37
  br i1 %10, label %11, label %22, !dbg !38

11:                                               ; preds = %8
  %12 = load i64, ptr %7, align 8, !dbg !39
  %13 = getelementptr inbounds [128 x i32], ptr @array, i64 0, i64 %12, !dbg !41
  %14 = load i32, ptr %13, align 4, !dbg !41
  %15 = load i32, ptr %6, align 4, !dbg !42
  %16 = add nsw i32 %15, %14, !dbg !42
  store i32 %16, ptr %6, align 4, !dbg !42
  %17 = load i32, ptr %6, align 4, !dbg !43
  %18 = add nsw i32 %17, 1, !dbg !43
  store i32 %18, ptr %6, align 4, !dbg !43
  br label %19, !dbg !44

19:                                               ; preds = %11
  %20 = load i64, ptr %7, align 8, !dbg !45
  %21 = add nsw i64 %20, 1, !dbg !45
  store i64 %21, ptr %7, align 8, !dbg !45
  br label %8, !dbg !46, !llvm.loop !47

22:                                               ; preds = %8
  %23 = load i32, ptr %6, align 4, !dbg !50
  ret i32 %23, !dbg !51
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!9, !10, !11, !12, !13, !14, !15}
!llvm.ident = !{!16}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "array", scope: !2, file: !3, line: 1, type: !5, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !4, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "main_global_zero_array/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "8843d67fa67dcf094992f4f4d2aa335f")
!4 = !{!0}
!5 = !DICompositeType(tag: DW_TAG_array_type, baseType: !6, size: 4096, elements: !7)
!6 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!7 = !{!8}
!8 = !DISubrange(count: 128)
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
!28 = !DILocalVariable(name: "ret", scope: !17, file: !3, line: 5, type: !6)
!29 = !DILocation(line: 5, column: 6, scope: !17)
!30 = !DILocalVariable(name: "i", scope: !31, file: !3, line: 6, type: !32)
!31 = distinct !DILexicalBlock(scope: !17, file: !3, line: 6, column: 2)
!32 = !DIBasicType(name: "long", size: 64, encoding: DW_ATE_signed)
!33 = !DILocation(line: 6, column: 12, scope: !31)
!34 = !DILocation(line: 6, column: 7, scope: !31)
!35 = !DILocation(line: 6, column: 19, scope: !36)
!36 = distinct !DILexicalBlock(scope: !31, file: !3, line: 6, column: 2)
!37 = !DILocation(line: 6, column: 21, scope: !36)
!38 = !DILocation(line: 6, column: 2, scope: !31)
!39 = !DILocation(line: 7, column: 16, scope: !40)
!40 = distinct !DILexicalBlock(scope: !36, file: !3, line: 6, column: 62)
!41 = !DILocation(line: 7, column: 10, scope: !40)
!42 = !DILocation(line: 7, column: 7, scope: !40)
!43 = !DILocation(line: 8, column: 6, scope: !40)
!44 = !DILocation(line: 9, column: 2, scope: !40)
!45 = !DILocation(line: 6, column: 58, scope: !36)
!46 = !DILocation(line: 6, column: 2, scope: !36)
!47 = distinct !{!47, !38, !48, !49}
!48 = !DILocation(line: 9, column: 2, scope: !31)
!49 = !{!"llvm.loop.mustprogress"}
!50 = !DILocation(line: 11, column: 9, scope: !17)
!51 = !DILocation(line: 11, column: 2, scope: !17)
