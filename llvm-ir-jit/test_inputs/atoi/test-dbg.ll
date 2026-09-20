; ModuleID = 'atoi/test.c'
source_filename = "atoi/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @atoi(ptr noundef %0) #0 !dbg !10 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !18, metadata !DIExpression()), !dbg !19
  call void @llvm.dbg.declare(metadata ptr %3, metadata !20, metadata !DIExpression()), !dbg !21
  store i32 0, ptr %3, align 4, !dbg !21
  call void @llvm.dbg.declare(metadata ptr %4, metadata !22, metadata !DIExpression()), !dbg !23
  store i32 1, ptr %4, align 4, !dbg !23
  br label %6, !dbg !24

6:                                                ; preds = %11, %1
  %7 = load ptr, ptr %2, align 8, !dbg !25
  %8 = load i8, ptr %7, align 1, !dbg !26
  %9 = sext i8 %8 to i32, !dbg !26
  %10 = icmp eq i32 %9, 32, !dbg !27
  br i1 %10, label %11, label %14, !dbg !24

11:                                               ; preds = %6
  %12 = load ptr, ptr %2, align 8, !dbg !28
  %13 = getelementptr inbounds i8, ptr %12, i32 1, !dbg !28
  store ptr %13, ptr %2, align 8, !dbg !28
  br label %6, !dbg !24, !llvm.loop !30

14:                                               ; preds = %6
  %15 = load ptr, ptr %2, align 8, !dbg !33
  %16 = load i8, ptr %15, align 1, !dbg !35
  %17 = sext i8 %16 to i32, !dbg !35
  %18 = icmp eq i32 %17, 45, !dbg !36
  br i1 %18, label %19, label %20, !dbg !37

19:                                               ; preds = %14
  store i32 -1, ptr %4, align 4, !dbg !38
  br label %20, !dbg !40

20:                                               ; preds = %19, %14
  br label %21, !dbg !41

21:                                               ; preds = %46, %20
  %22 = load ptr, ptr %2, align 8, !dbg !42
  %23 = load i8, ptr %22, align 1, !dbg !43
  %24 = sext i8 %23 to i32, !dbg !43
  %25 = icmp ne i32 %24, 0, !dbg !44
  br i1 %25, label %26, label %49, !dbg !41

26:                                               ; preds = %21
  %27 = load ptr, ptr %2, align 8, !dbg !45
  %28 = load i8, ptr %27, align 1, !dbg !48
  %29 = sext i8 %28 to i32, !dbg !48
  %30 = icmp sle i32 48, %29, !dbg !49
  br i1 %30, label %31, label %46, !dbg !50

31:                                               ; preds = %26
  %32 = load ptr, ptr %2, align 8, !dbg !51
  %33 = load i8, ptr %32, align 1, !dbg !52
  %34 = sext i8 %33 to i32, !dbg !52
  %35 = icmp sle i32 %34, 57, !dbg !53
  br i1 %35, label %36, label %46, !dbg !54

36:                                               ; preds = %31
  call void @llvm.dbg.declare(metadata ptr %5, metadata !55, metadata !DIExpression()), !dbg !57
  %37 = load ptr, ptr %2, align 8, !dbg !58
  %38 = load i8, ptr %37, align 1, !dbg !59
  %39 = sext i8 %38 to i32, !dbg !59
  %40 = sub nsw i32 %39, 48, !dbg !60
  store i32 %40, ptr %5, align 4, !dbg !57
  %41 = load i32, ptr %3, align 4, !dbg !61
  %42 = mul nsw i32 %41, 10, !dbg !61
  store i32 %42, ptr %3, align 4, !dbg !61
  %43 = load i32, ptr %5, align 4, !dbg !62
  %44 = load i32, ptr %3, align 4, !dbg !63
  %45 = add nsw i32 %44, %43, !dbg !63
  store i32 %45, ptr %3, align 4, !dbg !63
  br label %46, !dbg !64

46:                                               ; preds = %36, %31, %26
  %47 = load ptr, ptr %2, align 8, !dbg !65
  %48 = getelementptr inbounds i8, ptr %47, i32 1, !dbg !65
  store ptr %48, ptr %2, align 8, !dbg !65
  br label %21, !dbg !41, !llvm.loop !66

49:                                               ; preds = %21
  %50 = load i32, ptr %4, align 4, !dbg !68
  %51 = load i32, ptr %3, align 4, !dbg !69
  %52 = mul nsw i32 %50, %51, !dbg !70
  ret i32 %52, !dbg !71
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !72 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !77, metadata !DIExpression()), !dbg !78
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !79, metadata !DIExpression()), !dbg !80
  %6 = load i32, ptr %4, align 4, !dbg !81
  %7 = icmp eq i32 %6, 1, !dbg !83
  br i1 %7, label %8, label %9, !dbg !84

8:                                                ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !85
  br label %14, !dbg !85

9:                                                ; preds = %2
  %10 = load ptr, ptr %5, align 8, !dbg !87
  %11 = getelementptr inbounds ptr, ptr %10, i64 1, !dbg !87
  %12 = load ptr, ptr %11, align 8, !dbg !87
  %13 = call i32 @atoi(ptr noundef %12), !dbg !88
  store i32 %13, ptr %3, align 4, !dbg !89
  br label %14, !dbg !89

14:                                               ; preds = %9, %8
  %15 = load i32, ptr %3, align 4, !dbg !90
  ret i32 %15, !dbg !90
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "atoi/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "f1b909e72f0f5dcdf37b6df617112f8c")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "atoi", scope: !1, file: !1, line: 1, type: !11, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !16)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "str", arg: 1, scope: !10, file: !1, line: 1, type: !14)
!19 = !DILocation(line: 1, column: 22, scope: !10)
!20 = !DILocalVariable(name: "ret", scope: !10, file: !1, line: 2, type: !13)
!21 = !DILocation(line: 2, column: 6, scope: !10)
!22 = !DILocalVariable(name: "sign", scope: !10, file: !1, line: 3, type: !13)
!23 = !DILocation(line: 3, column: 6, scope: !10)
!24 = !DILocation(line: 6, column: 2, scope: !10)
!25 = !DILocation(line: 6, column: 10, scope: !10)
!26 = !DILocation(line: 6, column: 9, scope: !10)
!27 = !DILocation(line: 6, column: 14, scope: !10)
!28 = !DILocation(line: 7, column: 6, scope: !29)
!29 = distinct !DILexicalBlock(scope: !10, file: !1, line: 6, column: 22)
!30 = distinct !{!30, !24, !31, !32}
!31 = !DILocation(line: 8, column: 2, scope: !10)
!32 = !{!"llvm.loop.mustprogress"}
!33 = !DILocation(line: 11, column: 7, scope: !34)
!34 = distinct !DILexicalBlock(scope: !10, file: !1, line: 11, column: 6)
!35 = !DILocation(line: 11, column: 6, scope: !34)
!36 = !DILocation(line: 11, column: 11, scope: !34)
!37 = !DILocation(line: 11, column: 6, scope: !10)
!38 = !DILocation(line: 12, column: 8, scope: !39)
!39 = distinct !DILexicalBlock(scope: !34, file: !1, line: 11, column: 19)
!40 = !DILocation(line: 13, column: 2, scope: !39)
!41 = !DILocation(line: 16, column: 2, scope: !10)
!42 = !DILocation(line: 16, column: 10, scope: !10)
!43 = !DILocation(line: 16, column: 9, scope: !10)
!44 = !DILocation(line: 16, column: 14, scope: !10)
!45 = !DILocation(line: 17, column: 15, scope: !46)
!46 = distinct !DILexicalBlock(scope: !47, file: !1, line: 17, column: 7)
!47 = distinct !DILexicalBlock(scope: !10, file: !1, line: 16, column: 23)
!48 = !DILocation(line: 17, column: 14, scope: !46)
!49 = !DILocation(line: 17, column: 11, scope: !46)
!50 = !DILocation(line: 17, column: 19, scope: !46)
!51 = !DILocation(line: 17, column: 23, scope: !46)
!52 = !DILocation(line: 17, column: 22, scope: !46)
!53 = !DILocation(line: 17, column: 27, scope: !46)
!54 = !DILocation(line: 17, column: 7, scope: !47)
!55 = !DILocalVariable(name: "digit", scope: !56, file: !1, line: 18, type: !13)
!56 = distinct !DILexicalBlock(scope: !46, file: !1, line: 17, column: 35)
!57 = !DILocation(line: 18, column: 8, scope: !56)
!58 = !DILocation(line: 18, column: 17, scope: !56)
!59 = !DILocation(line: 18, column: 16, scope: !56)
!60 = !DILocation(line: 18, column: 21, scope: !56)
!61 = !DILocation(line: 19, column: 8, scope: !56)
!62 = !DILocation(line: 20, column: 11, scope: !56)
!63 = !DILocation(line: 20, column: 8, scope: !56)
!64 = !DILocation(line: 21, column: 3, scope: !56)
!65 = !DILocation(line: 24, column: 6, scope: !47)
!66 = distinct !{!66, !41, !67, !32}
!67 = !DILocation(line: 25, column: 2, scope: !10)
!68 = !DILocation(line: 27, column: 9, scope: !10)
!69 = !DILocation(line: 27, column: 16, scope: !10)
!70 = !DILocation(line: 27, column: 14, scope: !10)
!71 = !DILocation(line: 27, column: 2, scope: !10)
!72 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 30, type: !73, scopeLine: 31, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!73 = !DISubroutineType(types: !74)
!74 = !{!13, !13, !75}
!75 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !76, size: 64)
!76 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!77 = !DILocalVariable(name: "argc", arg: 1, scope: !72, file: !1, line: 30, type: !13)
!78 = !DILocation(line: 30, column: 15, scope: !72)
!79 = !DILocalVariable(name: "argv", arg: 2, scope: !72, file: !1, line: 30, type: !75)
!80 = !DILocation(line: 30, column: 27, scope: !72)
!81 = !DILocation(line: 32, column: 6, scope: !82)
!82 = distinct !DILexicalBlock(scope: !72, file: !1, line: 32, column: 6)
!83 = !DILocation(line: 32, column: 11, scope: !82)
!84 = !DILocation(line: 32, column: 6, scope: !72)
!85 = !DILocation(line: 33, column: 3, scope: !86)
!86 = distinct !DILexicalBlock(scope: !82, file: !1, line: 32, column: 17)
!87 = !DILocation(line: 36, column: 14, scope: !72)
!88 = !DILocation(line: 36, column: 9, scope: !72)
!89 = !DILocation(line: 36, column: 2, scope: !72)
!90 = !DILocation(line: 37, column: 1, scope: !72)
