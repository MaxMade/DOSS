; ModuleID = 'strcmp_eq/test.c'
source_filename = "strcmp_eq/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.str = private unnamed_addr constant [6 x i8] c"Hello\00", align 1, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !17 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !24, metadata !DIExpression()), !dbg !25
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !26, metadata !DIExpression()), !dbg !27
  %6 = call i32 @strcmp(ptr noundef @.str, ptr noundef @.str), !dbg !28
  ret i32 %6, !dbg !29
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @strcmp(ptr noundef %0, ptr noundef %1) #0 !dbg !30 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !35, metadata !DIExpression()), !dbg !36
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !37, metadata !DIExpression()), !dbg !38
  br label %6, !dbg !39

6:                                                ; preds = %29, %2
  %7 = load ptr, ptr %4, align 8, !dbg !40
  %8 = load i8, ptr %7, align 1, !dbg !41
  %9 = sext i8 %8 to i32, !dbg !41
  %10 = icmp ne i32 %9, 0, !dbg !42
  br i1 %10, label %11, label %34, !dbg !39

11:                                               ; preds = %6
  %12 = load ptr, ptr %4, align 8, !dbg !43
  %13 = load i8, ptr %12, align 1, !dbg !46
  %14 = sext i8 %13 to i32, !dbg !46
  %15 = load ptr, ptr %5, align 8, !dbg !47
  %16 = load i8, ptr %15, align 1, !dbg !48
  %17 = sext i8 %16 to i32, !dbg !48
  %18 = icmp slt i32 %14, %17, !dbg !49
  br i1 %18, label %19, label %20, !dbg !50

19:                                               ; preds = %11
  store i32 -1, ptr %3, align 4, !dbg !51
  br label %35, !dbg !51

20:                                               ; preds = %11
  %21 = load ptr, ptr %4, align 8, !dbg !53
  %22 = load i8, ptr %21, align 1, !dbg !55
  %23 = sext i8 %22 to i32, !dbg !55
  %24 = load ptr, ptr %5, align 8, !dbg !56
  %25 = load i8, ptr %24, align 1, !dbg !57
  %26 = sext i8 %25 to i32, !dbg !57
  %27 = icmp sgt i32 %23, %26, !dbg !58
  br i1 %27, label %28, label %29, !dbg !59

28:                                               ; preds = %20
  store i32 1, ptr %3, align 4, !dbg !60
  br label %35, !dbg !60

29:                                               ; preds = %20
  %30 = load ptr, ptr %4, align 8, !dbg !62
  %31 = getelementptr inbounds i8, ptr %30, i32 1, !dbg !62
  store ptr %31, ptr %4, align 8, !dbg !62
  %32 = load ptr, ptr %5, align 8, !dbg !63
  %33 = getelementptr inbounds i8, ptr %32, i32 1, !dbg !63
  store ptr %33, ptr %5, align 8, !dbg !63
  br label %6, !dbg !39, !llvm.loop !64

34:                                               ; preds = %6
  store i32 0, ptr %3, align 4, !dbg !67
  br label %35, !dbg !67

35:                                               ; preds = %34, %28, %19
  %36 = load i32, ptr %3, align 4, !dbg !68
  ret i32 %36, !dbg !68
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!7}
!llvm.module.flags = !{!9, !10, !11, !12, !13, !14, !15}
!llvm.ident = !{!16}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 21, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "strcmp_eq/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "dec74eb964e2f52e2d56b630851c2101")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 48, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 6)
!7 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, globals: !8, splitDebugInlining: false, nameTableKind: None)
!8 = !{!0}
!9 = !{i32 7, !"Dwarf Version", i32 5}
!10 = !{i32 2, !"Debug Info Version", i32 3}
!11 = !{i32 1, !"wchar_size", i32 4}
!12 = !{i32 8, !"PIC Level", i32 2}
!13 = !{i32 7, !"PIE Level", i32 2}
!14 = !{i32 7, !"uwtable", i32 2}
!15 = !{i32 7, !"frame-pointer", i32 2}
!16 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!17 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 20, type: !18, scopeLine: 20, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !7, retainedNodes: !23)
!18 = !DISubroutineType(types: !19)
!19 = !{!20, !20, !21}
!20 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!21 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !22, size: 64)
!22 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!23 = !{}
!24 = !DILocalVariable(name: "argc", arg: 1, scope: !17, file: !2, line: 20, type: !20)
!25 = !DILocation(line: 20, column: 15, scope: !17)
!26 = !DILocalVariable(name: "argv", arg: 2, scope: !17, file: !2, line: 20, type: !21)
!27 = !DILocation(line: 20, column: 27, scope: !17)
!28 = !DILocation(line: 21, column: 9, scope: !17)
!29 = !DILocation(line: 21, column: 2, scope: !17)
!30 = distinct !DISubprogram(name: "strcmp", scope: !2, file: !2, line: 3, type: !31, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !7, retainedNodes: !23)
!31 = !DISubroutineType(types: !32)
!32 = !{!20, !33, !33}
!33 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !34, size: 64)
!34 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!35 = !DILocalVariable(name: "s1", arg: 1, scope: !30, file: !2, line: 3, type: !33)
!36 = !DILocation(line: 3, column: 31, scope: !30)
!37 = !DILocalVariable(name: "s2", arg: 2, scope: !30, file: !2, line: 3, type: !33)
!38 = !DILocation(line: 3, column: 47, scope: !30)
!39 = !DILocation(line: 4, column: 2, scope: !30)
!40 = !DILocation(line: 4, column: 10, scope: !30)
!41 = !DILocation(line: 4, column: 9, scope: !30)
!42 = !DILocation(line: 4, column: 13, scope: !30)
!43 = !DILocation(line: 5, column: 8, scope: !44)
!44 = distinct !DILexicalBlock(scope: !45, file: !2, line: 5, column: 7)
!45 = distinct !DILexicalBlock(scope: !30, file: !2, line: 4, column: 22)
!46 = !DILocation(line: 5, column: 7, scope: !44)
!47 = !DILocation(line: 5, column: 14, scope: !44)
!48 = !DILocation(line: 5, column: 13, scope: !44)
!49 = !DILocation(line: 5, column: 11, scope: !44)
!50 = !DILocation(line: 5, column: 7, scope: !45)
!51 = !DILocation(line: 6, column: 4, scope: !52)
!52 = distinct !DILexicalBlock(scope: !44, file: !2, line: 5, column: 18)
!53 = !DILocation(line: 9, column: 8, scope: !54)
!54 = distinct !DILexicalBlock(scope: !45, file: !2, line: 9, column: 7)
!55 = !DILocation(line: 9, column: 7, scope: !54)
!56 = !DILocation(line: 9, column: 14, scope: !54)
!57 = !DILocation(line: 9, column: 13, scope: !54)
!58 = !DILocation(line: 9, column: 11, scope: !54)
!59 = !DILocation(line: 9, column: 7, scope: !45)
!60 = !DILocation(line: 10, column: 4, scope: !61)
!61 = distinct !DILexicalBlock(scope: !54, file: !2, line: 9, column: 18)
!62 = !DILocation(line: 13, column: 5, scope: !45)
!63 = !DILocation(line: 14, column: 5, scope: !45)
!64 = distinct !{!64, !39, !65, !66}
!65 = !DILocation(line: 15, column: 2, scope: !30)
!66 = !{!"llvm.loop.mustprogress"}
!67 = !DILocation(line: 17, column: 2, scope: !30)
!68 = !DILocation(line: 18, column: 1, scope: !30)
