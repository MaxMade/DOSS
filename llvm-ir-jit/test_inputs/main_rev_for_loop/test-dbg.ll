; ModuleID = 'main_rev_for_loop/test.c'
source_filename = "main_rev_for_loop/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.str = private unnamed_addr constant [5 x i8] c"test\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !22 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  %8 = load ptr, ptr %5, align 8, !dbg !33
  %9 = getelementptr inbounds ptr, ptr %8, i64 0, !dbg !33
  store ptr @.str, ptr %9, align 8, !dbg !34
  call void @llvm.dbg.declare(metadata ptr %6, metadata !35, metadata !DIExpression()), !dbg !37
  %10 = load i32, ptr %4, align 4, !dbg !38
  %11 = sub nsw i32 %10, 1, !dbg !39
  store i32 %11, ptr %6, align 4, !dbg !37
  br label %12, !dbg !40

12:                                               ; preds = %23, %2
  %13 = load i32, ptr %6, align 4, !dbg !41
  %14 = icmp sle i32 0, %13, !dbg !43
  br i1 %14, label %15, label %26, !dbg !44

15:                                               ; preds = %12
  call void @llvm.dbg.declare(metadata ptr %7, metadata !45, metadata !DIExpression()), !dbg !47
  %16 = load ptr, ptr %5, align 8, !dbg !48
  %17 = load i32, ptr %6, align 4, !dbg !49
  %18 = sext i32 %17 to i64, !dbg !48
  %19 = getelementptr inbounds ptr, ptr %16, i64 %18, !dbg !48
  %20 = load ptr, ptr %19, align 8, !dbg !48
  store ptr %20, ptr %7, align 8, !dbg !47
  %21 = load ptr, ptr %7, align 8, !dbg !50
  %22 = call i32 (ptr, ...) @printf(ptr noundef @.str.1, ptr noundef %21), !dbg !51
  br label %23, !dbg !52

23:                                               ; preds = %15
  %24 = load i32, ptr %6, align 4, !dbg !53
  %25 = add nsw i32 %24, -1, !dbg !53
  store i32 %25, ptr %6, align 4, !dbg !53
  br label %12, !dbg !54, !llvm.loop !55

26:                                               ; preds = %12
  %27 = load i32, ptr %4, align 4, !dbg !58
  ret i32 %27, !dbg !59
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

declare i32 @printf(ptr noundef, ...) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!12}
!llvm.module.flags = !{!14, !15, !16, !17, !18, !19, !20}
!llvm.ident = !{!21}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 5, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "main_rev_for_loop/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "7ddb790f23cfe1724a88515486071a1a")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 40, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 5)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 8, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 32, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 4)
!12 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !13, splitDebugInlining: false, nameTableKind: None)
!13 = !{!0, !7}
!14 = !{i32 7, !"Dwarf Version", i32 5}
!15 = !{i32 2, !"Debug Info Version", i32 3}
!16 = !{i32 1, !"wchar_size", i32 4}
!17 = !{i32 8, !"PIC Level", i32 2}
!18 = !{i32 7, !"PIE Level", i32 2}
!19 = !{i32 7, !"uwtable", i32 2}
!20 = !{i32 7, !"frame-pointer", i32 2}
!21 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!22 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 3, type: !23, scopeLine: 4, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !12, retainedNodes: !28)
!23 = !DISubroutineType(types: !24)
!24 = !{!25, !25, !26}
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!28 = !{}
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !22, file: !2, line: 3, type: !25)
!30 = !DILocation(line: 3, column: 15, scope: !22)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !22, file: !2, line: 3, type: !26)
!32 = !DILocation(line: 3, column: 27, scope: !22)
!33 = !DILocation(line: 5, column: 2, scope: !22)
!34 = !DILocation(line: 5, column: 10, scope: !22)
!35 = !DILocalVariable(name: "i", scope: !36, file: !2, line: 6, type: !25)
!36 = distinct !DILexicalBlock(scope: !22, file: !2, line: 6, column: 2)
!37 = !DILocation(line: 6, column: 11, scope: !36)
!38 = !DILocation(line: 6, column: 15, scope: !36)
!39 = !DILocation(line: 6, column: 20, scope: !36)
!40 = !DILocation(line: 6, column: 7, scope: !36)
!41 = !DILocation(line: 6, column: 30, scope: !42)
!42 = distinct !DILexicalBlock(scope: !36, file: !2, line: 6, column: 2)
!43 = !DILocation(line: 6, column: 27, scope: !42)
!44 = !DILocation(line: 6, column: 2, scope: !36)
!45 = !DILocalVariable(name: "arg", scope: !46, file: !2, line: 7, type: !27)
!46 = distinct !DILexicalBlock(scope: !42, file: !2, line: 6, column: 38)
!47 = !DILocation(line: 7, column: 9, scope: !46)
!48 = !DILocation(line: 7, column: 15, scope: !46)
!49 = !DILocation(line: 7, column: 20, scope: !46)
!50 = !DILocation(line: 8, column: 18, scope: !46)
!51 = !DILocation(line: 8, column: 3, scope: !46)
!52 = !DILocation(line: 9, column: 2, scope: !46)
!53 = !DILocation(line: 6, column: 34, scope: !42)
!54 = !DILocation(line: 6, column: 2, scope: !42)
!55 = distinct !{!55, !44, !56, !57}
!56 = !DILocation(line: 9, column: 2, scope: !36)
!57 = !{!"llvm.loop.mustprogress"}
!58 = !DILocation(line: 10, column: 9, scope: !22)
!59 = !DILocation(line: 10, column: 2, scope: !22)
