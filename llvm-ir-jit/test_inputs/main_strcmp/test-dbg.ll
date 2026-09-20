; ModuleID = 'main_strcmp/test.c'
source_filename = "main_strcmp/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @strcmp(ptr noundef %0, ptr noundef %1) #0 !dbg !14 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !22, metadata !DIExpression()), !dbg !23
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !24, metadata !DIExpression()), !dbg !25
  call void @llvm.dbg.declare(metadata ptr %6, metadata !26, metadata !DIExpression()), !dbg !27
  %8 = load ptr, ptr %4, align 8, !dbg !28
  store ptr %8, ptr %6, align 8, !dbg !27
  call void @llvm.dbg.declare(metadata ptr %7, metadata !29, metadata !DIExpression()), !dbg !30
  %9 = load ptr, ptr %5, align 8, !dbg !31
  store ptr %9, ptr %7, align 8, !dbg !30
  br label %10, !dbg !32

10:                                               ; preds = %39, %2
  %11 = load ptr, ptr %6, align 8, !dbg !33
  %12 = load i8, ptr %11, align 1, !dbg !34
  %13 = zext i8 %12 to i32, !dbg !34
  %14 = icmp ne i32 %13, 0, !dbg !35
  br i1 %14, label %15, label %44, !dbg !32

15:                                               ; preds = %10
  %16 = load ptr, ptr %7, align 8, !dbg !36
  %17 = load i8, ptr %16, align 1, !dbg !39
  %18 = zext i8 %17 to i32, !dbg !39
  %19 = icmp eq i32 %18, 0, !dbg !40
  br i1 %19, label %20, label %21, !dbg !41

20:                                               ; preds = %15
  store i32 1, ptr %3, align 4, !dbg !42
  br label %51, !dbg !42

21:                                               ; preds = %15
  %22 = load ptr, ptr %7, align 8, !dbg !44
  %23 = load i8, ptr %22, align 1, !dbg !46
  %24 = zext i8 %23 to i32, !dbg !46
  %25 = load ptr, ptr %6, align 8, !dbg !47
  %26 = load i8, ptr %25, align 1, !dbg !48
  %27 = zext i8 %26 to i32, !dbg !48
  %28 = icmp sgt i32 %24, %27, !dbg !49
  br i1 %28, label %29, label %30, !dbg !50

29:                                               ; preds = %21
  store i32 -1, ptr %3, align 4, !dbg !51
  br label %51, !dbg !51

30:                                               ; preds = %21
  %31 = load ptr, ptr %6, align 8, !dbg !53
  %32 = load i8, ptr %31, align 1, !dbg !55
  %33 = zext i8 %32 to i32, !dbg !55
  %34 = load ptr, ptr %7, align 8, !dbg !56
  %35 = load i8, ptr %34, align 1, !dbg !57
  %36 = zext i8 %35 to i32, !dbg !57
  %37 = icmp sgt i32 %33, %36, !dbg !58
  br i1 %37, label %38, label %39, !dbg !59

38:                                               ; preds = %30
  store i32 1, ptr %3, align 4, !dbg !60
  br label %51, !dbg !60

39:                                               ; preds = %30
  %40 = load ptr, ptr %6, align 8, !dbg !62
  %41 = getelementptr inbounds i8, ptr %40, i32 1, !dbg !62
  store ptr %41, ptr %6, align 8, !dbg !62
  %42 = load ptr, ptr %7, align 8, !dbg !63
  %43 = getelementptr inbounds i8, ptr %42, i32 1, !dbg !63
  store ptr %43, ptr %7, align 8, !dbg !63
  br label %10, !dbg !32, !llvm.loop !64

44:                                               ; preds = %10
  %45 = load ptr, ptr %7, align 8, !dbg !67
  %46 = load i8, ptr %45, align 1, !dbg !69
  %47 = zext i8 %46 to i32, !dbg !69
  %48 = icmp ne i32 %47, 0, !dbg !70
  br i1 %48, label %49, label %50, !dbg !71

49:                                               ; preds = %44
  store i32 -1, ptr %3, align 4, !dbg !72
  br label %51, !dbg !72

50:                                               ; preds = %44
  store i32 0, ptr %3, align 4, !dbg !73
  br label %51, !dbg !73

51:                                               ; preds = %50, %49, %38, %29, %20
  %52 = load i32, ptr %3, align 4, !dbg !74
  ret i32 %52, !dbg !74
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !75 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !80, metadata !DIExpression()), !dbg !81
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !82, metadata !DIExpression()), !dbg !83
  %6 = load i32, ptr %4, align 4, !dbg !84
  %7 = icmp slt i32 %6, 3, !dbg !86
  br i1 %7, label %8, label %9, !dbg !87

8:                                                ; preds = %2
  store i32 -2, ptr %3, align 4, !dbg !88
  br label %17, !dbg !88

9:                                                ; preds = %2
  %10 = load ptr, ptr %5, align 8, !dbg !90
  %11 = getelementptr inbounds ptr, ptr %10, i64 1, !dbg !90
  %12 = load ptr, ptr %11, align 8, !dbg !90
  %13 = load ptr, ptr %5, align 8, !dbg !91
  %14 = getelementptr inbounds ptr, ptr %13, i64 2, !dbg !91
  %15 = load ptr, ptr %14, align 8, !dbg !91
  %16 = call i32 @strcmp(ptr noundef %12, ptr noundef %15), !dbg !92
  store i32 %16, ptr %3, align 4, !dbg !93
  br label %17, !dbg !93

17:                                               ; preds = %9, %8
  %18 = load i32, ptr %3, align 4, !dbg !94
  ret i32 %18, !dbg !94
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!6, !7, !8, !9, !10, !11, !12}
!llvm.ident = !{!13}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !2, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_strcmp/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "f33a01ef821d74746e87a9c960a8fd46")
!2 = !{!3}
!3 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!4 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !5)
!5 = !DIBasicType(name: "unsigned char", size: 8, encoding: DW_ATE_unsigned_char)
!6 = !{i32 7, !"Dwarf Version", i32 5}
!7 = !{i32 2, !"Debug Info Version", i32 3}
!8 = !{i32 1, !"wchar_size", i32 4}
!9 = !{i32 8, !"PIC Level", i32 2}
!10 = !{i32 7, !"PIE Level", i32 2}
!11 = !{i32 7, !"uwtable", i32 2}
!12 = !{i32 7, !"frame-pointer", i32 2}
!13 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!14 = distinct !DISubprogram(name: "strcmp", scope: !1, file: !1, line: 1, type: !15, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !21)
!15 = !DISubroutineType(types: !16)
!16 = !{!17, !18, !18}
!17 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!18 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !19, size: 64)
!19 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !20)
!20 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!21 = !{}
!22 = !DILocalVariable(name: "s1", arg: 1, scope: !14, file: !1, line: 1, type: !18)
!23 = !DILocation(line: 1, column: 24, scope: !14)
!24 = !DILocalVariable(name: "s2", arg: 2, scope: !14, file: !1, line: 1, type: !18)
!25 = !DILocation(line: 1, column: 40, scope: !14)
!26 = !DILocalVariable(name: "p1", scope: !14, file: !1, line: 2, type: !3)
!27 = !DILocation(line: 2, column: 23, scope: !14)
!28 = !DILocation(line: 2, column: 51, scope: !14)
!29 = !DILocalVariable(name: "p2", scope: !14, file: !1, line: 3, type: !3)
!30 = !DILocation(line: 3, column: 23, scope: !14)
!31 = !DILocation(line: 3, column: 51, scope: !14)
!32 = !DILocation(line: 5, column: 2, scope: !14)
!33 = !DILocation(line: 5, column: 10, scope: !14)
!34 = !DILocation(line: 5, column: 9, scope: !14)
!35 = !DILocation(line: 5, column: 13, scope: !14)
!36 = !DILocation(line: 6, column: 8, scope: !37)
!37 = distinct !DILexicalBlock(scope: !38, file: !1, line: 6, column: 7)
!38 = distinct !DILexicalBlock(scope: !14, file: !1, line: 5, column: 22)
!39 = !DILocation(line: 6, column: 7, scope: !37)
!40 = !DILocation(line: 6, column: 11, scope: !37)
!41 = !DILocation(line: 6, column: 7, scope: !38)
!42 = !DILocation(line: 7, column: 4, scope: !43)
!43 = distinct !DILexicalBlock(scope: !37, file: !1, line: 6, column: 20)
!44 = !DILocation(line: 9, column: 8, scope: !45)
!45 = distinct !DILexicalBlock(scope: !38, file: !1, line: 9, column: 7)
!46 = !DILocation(line: 9, column: 7, scope: !45)
!47 = !DILocation(line: 9, column: 14, scope: !45)
!48 = !DILocation(line: 9, column: 13, scope: !45)
!49 = !DILocation(line: 9, column: 11, scope: !45)
!50 = !DILocation(line: 9, column: 7, scope: !38)
!51 = !DILocation(line: 10, column: 4, scope: !52)
!52 = distinct !DILexicalBlock(scope: !45, file: !1, line: 9, column: 18)
!53 = !DILocation(line: 12, column: 8, scope: !54)
!54 = distinct !DILexicalBlock(scope: !38, file: !1, line: 12, column: 7)
!55 = !DILocation(line: 12, column: 7, scope: !54)
!56 = !DILocation(line: 12, column: 14, scope: !54)
!57 = !DILocation(line: 12, column: 13, scope: !54)
!58 = !DILocation(line: 12, column: 11, scope: !54)
!59 = !DILocation(line: 12, column: 7, scope: !38)
!60 = !DILocation(line: 13, column: 4, scope: !61)
!61 = distinct !DILexicalBlock(scope: !54, file: !1, line: 12, column: 18)
!62 = !DILocation(line: 16, column: 5, scope: !38)
!63 = !DILocation(line: 17, column: 5, scope: !38)
!64 = distinct !{!64, !32, !65, !66}
!65 = !DILocation(line: 18, column: 2, scope: !14)
!66 = !{!"llvm.loop.mustprogress"}
!67 = !DILocation(line: 20, column: 7, scope: !68)
!68 = distinct !DILexicalBlock(scope: !14, file: !1, line: 20, column: 6)
!69 = !DILocation(line: 20, column: 6, scope: !68)
!70 = !DILocation(line: 20, column: 10, scope: !68)
!71 = !DILocation(line: 20, column: 6, scope: !14)
!72 = !DILocation(line: 20, column: 19, scope: !68)
!73 = !DILocation(line: 22, column: 2, scope: !14)
!74 = !DILocation(line: 23, column: 1, scope: !14)
!75 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 24, type: !76, scopeLine: 25, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !21)
!76 = !DISubroutineType(types: !77)
!77 = !{!17, !17, !78}
!78 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !79, size: 64)
!79 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !20, size: 64)
!80 = !DILocalVariable(name: "argc", arg: 1, scope: !75, file: !1, line: 24, type: !17)
!81 = !DILocation(line: 24, column: 15, scope: !75)
!82 = !DILocalVariable(name: "argv", arg: 2, scope: !75, file: !1, line: 24, type: !78)
!83 = !DILocation(line: 24, column: 27, scope: !75)
!84 = !DILocation(line: 26, column: 6, scope: !85)
!85 = distinct !DILexicalBlock(scope: !75, file: !1, line: 26, column: 6)
!86 = !DILocation(line: 26, column: 11, scope: !85)
!87 = !DILocation(line: 26, column: 6, scope: !75)
!88 = !DILocation(line: 27, column: 3, scope: !89)
!89 = distinct !DILexicalBlock(scope: !85, file: !1, line: 26, column: 16)
!90 = !DILocation(line: 30, column: 16, scope: !75)
!91 = !DILocation(line: 30, column: 25, scope: !75)
!92 = !DILocation(line: 30, column: 9, scope: !75)
!93 = !DILocation(line: 30, column: 2, scope: !75)
!94 = !DILocation(line: 31, column: 1, scope: !75)
