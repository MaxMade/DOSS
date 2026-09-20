; ModuleID = 'libc_fprintf/test.c'
source_filename = "libc_fprintf/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@stderr = external global ptr, align 8
@.str = private unnamed_addr constant [19 x i8] c"Usage: %s STRINGS\0A\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [4 x i8] c"%s\0A\00", align 1, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !22 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  %7 = load i32, ptr %4, align 4, !dbg !33
  %8 = icmp slt i32 %7, 2, !dbg !35
  br i1 %8, label %9, label %15, !dbg !36

9:                                                ; preds = %2
  %10 = load ptr, ptr @stderr, align 8, !dbg !37
  %11 = load ptr, ptr %5, align 8, !dbg !39
  %12 = getelementptr inbounds ptr, ptr %11, i64 0, !dbg !39
  %13 = load ptr, ptr %12, align 8, !dbg !39
  %14 = call i32 (ptr, ptr, ...) @fprintf(ptr noundef %10, ptr noundef @.str, ptr noundef %13), !dbg !40
  store i32 1, ptr %3, align 4, !dbg !41
  br label %31, !dbg !41

15:                                               ; preds = %2
  call void @llvm.dbg.declare(metadata ptr %6, metadata !42, metadata !DIExpression()), !dbg !44
  store i32 1, ptr %6, align 4, !dbg !44
  br label %16, !dbg !45

16:                                               ; preds = %27, %15
  %17 = load i32, ptr %6, align 4, !dbg !46
  %18 = load i32, ptr %4, align 4, !dbg !48
  %19 = icmp slt i32 %17, %18, !dbg !49
  br i1 %19, label %20, label %30, !dbg !50

20:                                               ; preds = %16
  %21 = load ptr, ptr %5, align 8, !dbg !51
  %22 = load i32, ptr %6, align 4, !dbg !53
  %23 = sext i32 %22 to i64, !dbg !51
  %24 = getelementptr inbounds ptr, ptr %21, i64 %23, !dbg !51
  %25 = load ptr, ptr %24, align 8, !dbg !51
  %26 = call i32 (ptr, ...) @printf(ptr noundef @.str.1, ptr noundef %25), !dbg !54
  br label %27, !dbg !55

27:                                               ; preds = %20
  %28 = load i32, ptr %6, align 4, !dbg !56
  %29 = add nsw i32 %28, 1, !dbg !56
  store i32 %29, ptr %6, align 4, !dbg !56
  br label %16, !dbg !57, !llvm.loop !58

30:                                               ; preds = %16
  store i32 0, ptr %3, align 4, !dbg !61
  br label %31, !dbg !61

31:                                               ; preds = %30, %9
  %32 = load i32, ptr %3, align 4, !dbg !62
  ret i32 %32, !dbg !62
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

declare i32 @fprintf(ptr noundef, ptr noundef, ...) #2

declare i32 @printf(ptr noundef, ...) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!12}
!llvm.module.flags = !{!14, !15, !16, !17, !18, !19, !20}
!llvm.ident = !{!21}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 7, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "libc_fprintf/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "414e0a8959d5439035ecac4bf0558ad2")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 152, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 19)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 12, type: !9, isLocal: true, isDefinition: true)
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
!22 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 4, type: !23, scopeLine: 5, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !12, retainedNodes: !28)
!23 = !DISubroutineType(types: !24)
!24 = !{!25, !25, !26}
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!28 = !{}
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !22, file: !2, line: 4, type: !25)
!30 = !DILocation(line: 4, column: 15, scope: !22)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !22, file: !2, line: 4, type: !26)
!32 = !DILocation(line: 4, column: 27, scope: !22)
!33 = !DILocation(line: 6, column: 6, scope: !34)
!34 = distinct !DILexicalBlock(scope: !22, file: !2, line: 6, column: 6)
!35 = !DILocation(line: 6, column: 11, scope: !34)
!36 = !DILocation(line: 6, column: 6, scope: !22)
!37 = !DILocation(line: 7, column: 11, scope: !38)
!38 = distinct !DILexicalBlock(scope: !34, file: !2, line: 6, column: 16)
!39 = !DILocation(line: 7, column: 42, scope: !38)
!40 = !DILocation(line: 7, column: 3, scope: !38)
!41 = !DILocation(line: 8, column: 3, scope: !38)
!42 = !DILocalVariable(name: "i", scope: !43, file: !2, line: 11, type: !25)
!43 = distinct !DILexicalBlock(scope: !22, file: !2, line: 11, column: 2)
!44 = !DILocation(line: 11, column: 11, scope: !43)
!45 = !DILocation(line: 11, column: 7, scope: !43)
!46 = !DILocation(line: 11, column: 18, scope: !47)
!47 = distinct !DILexicalBlock(scope: !43, file: !2, line: 11, column: 2)
!48 = !DILocation(line: 11, column: 22, scope: !47)
!49 = !DILocation(line: 11, column: 20, scope: !47)
!50 = !DILocation(line: 11, column: 2, scope: !43)
!51 = !DILocation(line: 12, column: 18, scope: !52)
!52 = distinct !DILexicalBlock(scope: !47, file: !2, line: 11, column: 33)
!53 = !DILocation(line: 12, column: 23, scope: !52)
!54 = !DILocation(line: 12, column: 3, scope: !52)
!55 = !DILocation(line: 13, column: 2, scope: !52)
!56 = !DILocation(line: 11, column: 29, scope: !47)
!57 = !DILocation(line: 11, column: 2, scope: !47)
!58 = distinct !{!58, !50, !59, !60}
!59 = !DILocation(line: 13, column: 2, scope: !43)
!60 = !{!"llvm.loop.mustprogress"}
!61 = !DILocation(line: 14, column: 2, scope: !22)
!62 = !DILocation(line: 15, column: 1, scope: !22)
