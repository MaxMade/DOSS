; ModuleID = 'strcmp_ne/test.c'
source_filename = "strcmp_ne/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.str = private unnamed_addr constant [13 x i8] c"Hello World!\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [9 x i8] c"Hello 42\00", align 1, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !22 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  %6 = call i32 @strcmp(ptr noundef @.str, ptr noundef @.str.1), !dbg !33
  ret i32 %6, !dbg !34
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @strcmp(ptr noundef %0, ptr noundef %1) #0 !dbg !35 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !40, metadata !DIExpression()), !dbg !41
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !42, metadata !DIExpression()), !dbg !43
  br label %6, !dbg !44

6:                                                ; preds = %29, %2
  %7 = load ptr, ptr %4, align 8, !dbg !45
  %8 = load i8, ptr %7, align 1, !dbg !46
  %9 = sext i8 %8 to i32, !dbg !46
  %10 = icmp ne i32 %9, 0, !dbg !47
  br i1 %10, label %11, label %34, !dbg !44

11:                                               ; preds = %6
  %12 = load ptr, ptr %4, align 8, !dbg !48
  %13 = load i8, ptr %12, align 1, !dbg !51
  %14 = sext i8 %13 to i32, !dbg !51
  %15 = load ptr, ptr %5, align 8, !dbg !52
  %16 = load i8, ptr %15, align 1, !dbg !53
  %17 = sext i8 %16 to i32, !dbg !53
  %18 = icmp slt i32 %14, %17, !dbg !54
  br i1 %18, label %19, label %20, !dbg !55

19:                                               ; preds = %11
  store i32 -1, ptr %3, align 4, !dbg !56
  br label %35, !dbg !56

20:                                               ; preds = %11
  %21 = load ptr, ptr %4, align 8, !dbg !58
  %22 = load i8, ptr %21, align 1, !dbg !60
  %23 = sext i8 %22 to i32, !dbg !60
  %24 = load ptr, ptr %5, align 8, !dbg !61
  %25 = load i8, ptr %24, align 1, !dbg !62
  %26 = sext i8 %25 to i32, !dbg !62
  %27 = icmp sgt i32 %23, %26, !dbg !63
  br i1 %27, label %28, label %29, !dbg !64

28:                                               ; preds = %20
  store i32 1, ptr %3, align 4, !dbg !65
  br label %35, !dbg !65

29:                                               ; preds = %20
  %30 = load ptr, ptr %4, align 8, !dbg !67
  %31 = getelementptr inbounds i8, ptr %30, i32 1, !dbg !67
  store ptr %31, ptr %4, align 8, !dbg !67
  %32 = load ptr, ptr %5, align 8, !dbg !68
  %33 = getelementptr inbounds i8, ptr %32, i32 1, !dbg !68
  store ptr %33, ptr %5, align 8, !dbg !68
  br label %6, !dbg !44, !llvm.loop !69

34:                                               ; preds = %6
  store i32 0, ptr %3, align 4, !dbg !72
  br label %35, !dbg !72

35:                                               ; preds = %34, %28, %19
  %36 = load i32, ptr %3, align 4, !dbg !73
  ret i32 %36, !dbg !73
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!12}
!llvm.module.flags = !{!14, !15, !16, !17, !18, !19, !20}
!llvm.ident = !{!21}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 21, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "strcmp_ne/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "2f2ed6eb097374247a4a2197979dfd04")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 104, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 13)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 21, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 72, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 9)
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
!22 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 20, type: !23, scopeLine: 20, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !12, retainedNodes: !28)
!23 = !DISubroutineType(types: !24)
!24 = !{!25, !25, !26}
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!28 = !{}
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !22, file: !2, line: 20, type: !25)
!30 = !DILocation(line: 20, column: 15, scope: !22)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !22, file: !2, line: 20, type: !26)
!32 = !DILocation(line: 20, column: 27, scope: !22)
!33 = !DILocation(line: 21, column: 9, scope: !22)
!34 = !DILocation(line: 21, column: 2, scope: !22)
!35 = distinct !DISubprogram(name: "strcmp", scope: !2, file: !2, line: 3, type: !36, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !12, retainedNodes: !28)
!36 = !DISubroutineType(types: !37)
!37 = !{!25, !38, !38}
!38 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !39, size: 64)
!39 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!40 = !DILocalVariable(name: "s1", arg: 1, scope: !35, file: !2, line: 3, type: !38)
!41 = !DILocation(line: 3, column: 31, scope: !35)
!42 = !DILocalVariable(name: "s2", arg: 2, scope: !35, file: !2, line: 3, type: !38)
!43 = !DILocation(line: 3, column: 47, scope: !35)
!44 = !DILocation(line: 4, column: 2, scope: !35)
!45 = !DILocation(line: 4, column: 10, scope: !35)
!46 = !DILocation(line: 4, column: 9, scope: !35)
!47 = !DILocation(line: 4, column: 13, scope: !35)
!48 = !DILocation(line: 5, column: 8, scope: !49)
!49 = distinct !DILexicalBlock(scope: !50, file: !2, line: 5, column: 7)
!50 = distinct !DILexicalBlock(scope: !35, file: !2, line: 4, column: 22)
!51 = !DILocation(line: 5, column: 7, scope: !49)
!52 = !DILocation(line: 5, column: 14, scope: !49)
!53 = !DILocation(line: 5, column: 13, scope: !49)
!54 = !DILocation(line: 5, column: 11, scope: !49)
!55 = !DILocation(line: 5, column: 7, scope: !50)
!56 = !DILocation(line: 6, column: 4, scope: !57)
!57 = distinct !DILexicalBlock(scope: !49, file: !2, line: 5, column: 18)
!58 = !DILocation(line: 9, column: 8, scope: !59)
!59 = distinct !DILexicalBlock(scope: !50, file: !2, line: 9, column: 7)
!60 = !DILocation(line: 9, column: 7, scope: !59)
!61 = !DILocation(line: 9, column: 14, scope: !59)
!62 = !DILocation(line: 9, column: 13, scope: !59)
!63 = !DILocation(line: 9, column: 11, scope: !59)
!64 = !DILocation(line: 9, column: 7, scope: !50)
!65 = !DILocation(line: 10, column: 4, scope: !66)
!66 = distinct !DILexicalBlock(scope: !59, file: !2, line: 9, column: 18)
!67 = !DILocation(line: 13, column: 5, scope: !50)
!68 = !DILocation(line: 14, column: 5, scope: !50)
!69 = distinct !{!69, !44, !70, !71}
!70 = !DILocation(line: 15, column: 2, scope: !35)
!71 = !{!"llvm.loop.mustprogress"}
!72 = !DILocation(line: 17, column: 2, scope: !35)
!73 = !DILocation(line: 18, column: 1, scope: !35)
