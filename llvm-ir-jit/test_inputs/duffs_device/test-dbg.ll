; ModuleID = 'duffs_device/test.c'
source_filename = "duffs_device/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.src = private unnamed_addr constant [8 x i32] [i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7, i32 8], align 16
@.str = private unnamed_addr constant [10 x i8] c"%d == %d\0A\00", align 1, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @copy(ptr noundef %0, ptr noundef %1, i64 noundef %2) #0 !dbg !17 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !28, metadata !DIExpression()), !dbg !29
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !30, metadata !DIExpression()), !dbg !31
  store i64 %2, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !32, metadata !DIExpression()), !dbg !33
  call void @llvm.dbg.declare(metadata ptr %7, metadata !34, metadata !DIExpression()), !dbg !35
  %8 = load i64, ptr %6, align 8, !dbg !36
  %9 = add i64 %8, 7, !dbg !37
  %10 = udiv i64 %9, 8, !dbg !38
  %11 = trunc i64 %10 to i32, !dbg !39
  store i32 %11, ptr %7, align 4, !dbg !35
  %12 = load i64, ptr %6, align 8, !dbg !40
  %13 = urem i64 %12, 8, !dbg !41
  switch i64 %13, label %68 [
    i64 0, label %14
    i64 7, label %21
    i64 6, label %27
    i64 5, label %33
    i64 4, label %39
    i64 3, label %45
    i64 2, label %51
    i64 1, label %57
  ], !dbg !42

14:                                               ; preds = %3
  br label %15, !dbg !43

15:                                               ; preds = %63, %14
  %16 = load ptr, ptr %5, align 8, !dbg !45
  %17 = getelementptr inbounds i32, ptr %16, i32 1, !dbg !45
  store ptr %17, ptr %5, align 8, !dbg !45
  %18 = load i32, ptr %16, align 4, !dbg !47
  %19 = load ptr, ptr %4, align 8, !dbg !48
  %20 = getelementptr inbounds i32, ptr %19, i32 1, !dbg !48
  store ptr %20, ptr %4, align 8, !dbg !48
  store i32 %18, ptr %19, align 4, !dbg !49
  br label %21, !dbg !50

21:                                               ; preds = %3, %15
  %22 = load ptr, ptr %5, align 8, !dbg !51
  %23 = getelementptr inbounds i32, ptr %22, i32 1, !dbg !51
  store ptr %23, ptr %5, align 8, !dbg !51
  %24 = load i32, ptr %22, align 4, !dbg !52
  %25 = load ptr, ptr %4, align 8, !dbg !53
  %26 = getelementptr inbounds i32, ptr %25, i32 1, !dbg !53
  store ptr %26, ptr %4, align 8, !dbg !53
  store i32 %24, ptr %25, align 4, !dbg !54
  br label %27, !dbg !55

27:                                               ; preds = %3, %21
  %28 = load ptr, ptr %5, align 8, !dbg !56
  %29 = getelementptr inbounds i32, ptr %28, i32 1, !dbg !56
  store ptr %29, ptr %5, align 8, !dbg !56
  %30 = load i32, ptr %28, align 4, !dbg !57
  %31 = load ptr, ptr %4, align 8, !dbg !58
  %32 = getelementptr inbounds i32, ptr %31, i32 1, !dbg !58
  store ptr %32, ptr %4, align 8, !dbg !58
  store i32 %30, ptr %31, align 4, !dbg !59
  br label %33, !dbg !60

33:                                               ; preds = %3, %27
  %34 = load ptr, ptr %5, align 8, !dbg !61
  %35 = getelementptr inbounds i32, ptr %34, i32 1, !dbg !61
  store ptr %35, ptr %5, align 8, !dbg !61
  %36 = load i32, ptr %34, align 4, !dbg !62
  %37 = load ptr, ptr %4, align 8, !dbg !63
  %38 = getelementptr inbounds i32, ptr %37, i32 1, !dbg !63
  store ptr %38, ptr %4, align 8, !dbg !63
  store i32 %36, ptr %37, align 4, !dbg !64
  br label %39, !dbg !65

39:                                               ; preds = %3, %33
  %40 = load ptr, ptr %5, align 8, !dbg !66
  %41 = getelementptr inbounds i32, ptr %40, i32 1, !dbg !66
  store ptr %41, ptr %5, align 8, !dbg !66
  %42 = load i32, ptr %40, align 4, !dbg !67
  %43 = load ptr, ptr %4, align 8, !dbg !68
  %44 = getelementptr inbounds i32, ptr %43, i32 1, !dbg !68
  store ptr %44, ptr %4, align 8, !dbg !68
  store i32 %42, ptr %43, align 4, !dbg !69
  br label %45, !dbg !70

45:                                               ; preds = %3, %39
  %46 = load ptr, ptr %5, align 8, !dbg !71
  %47 = getelementptr inbounds i32, ptr %46, i32 1, !dbg !71
  store ptr %47, ptr %5, align 8, !dbg !71
  %48 = load i32, ptr %46, align 4, !dbg !72
  %49 = load ptr, ptr %4, align 8, !dbg !73
  %50 = getelementptr inbounds i32, ptr %49, i32 1, !dbg !73
  store ptr %50, ptr %4, align 8, !dbg !73
  store i32 %48, ptr %49, align 4, !dbg !74
  br label %51, !dbg !75

51:                                               ; preds = %3, %45
  %52 = load ptr, ptr %5, align 8, !dbg !76
  %53 = getelementptr inbounds i32, ptr %52, i32 1, !dbg !76
  store ptr %53, ptr %5, align 8, !dbg !76
  %54 = load i32, ptr %52, align 4, !dbg !77
  %55 = load ptr, ptr %4, align 8, !dbg !78
  %56 = getelementptr inbounds i32, ptr %55, i32 1, !dbg !78
  store ptr %56, ptr %4, align 8, !dbg !78
  store i32 %54, ptr %55, align 4, !dbg !79
  br label %57, !dbg !80

57:                                               ; preds = %3, %51
  %58 = load ptr, ptr %5, align 8, !dbg !81
  %59 = getelementptr inbounds i32, ptr %58, i32 1, !dbg !81
  store ptr %59, ptr %5, align 8, !dbg !81
  %60 = load i32, ptr %58, align 4, !dbg !82
  %61 = load ptr, ptr %4, align 8, !dbg !83
  %62 = getelementptr inbounds i32, ptr %61, i32 1, !dbg !83
  store ptr %62, ptr %4, align 8, !dbg !83
  store i32 %60, ptr %61, align 4, !dbg !84
  br label %63, !dbg !85

63:                                               ; preds = %57
  %64 = load i32, ptr %7, align 4, !dbg !86
  %65 = add nsw i32 %64, -1, !dbg !86
  store i32 %65, ptr %7, align 4, !dbg !86
  %66 = icmp sgt i32 %65, 0, !dbg !87
  br i1 %66, label %15, label %67, !dbg !85, !llvm.loop !88

67:                                               ; preds = %63
  br label %68, !dbg !91

68:                                               ; preds = %67, %3
  ret void, !dbg !92
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !93 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [8 x i32], align 16
  %7 = alloca [8 x i32], align 16
  %8 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !98, metadata !DIExpression()), !dbg !99
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !100, metadata !DIExpression()), !dbg !101
  call void @llvm.dbg.declare(metadata ptr %6, metadata !102, metadata !DIExpression()), !dbg !106
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.src, i64 32, i1 false), !dbg !106
  call void @llvm.dbg.declare(metadata ptr %7, metadata !107, metadata !DIExpression()), !dbg !108
  %9 = getelementptr inbounds [8 x i32], ptr %7, i64 0, i64 0, !dbg !109
  %10 = getelementptr inbounds [8 x i32], ptr %6, i64 0, i64 0, !dbg !110
  call void @copy(ptr noundef %9, ptr noundef %10, i64 noundef 8), !dbg !111
  call void @llvm.dbg.declare(metadata ptr %8, metadata !112, metadata !DIExpression()), !dbg !114
  store i64 0, ptr %8, align 8, !dbg !114
  br label %11, !dbg !115

11:                                               ; preds = %22, %2
  %12 = load i64, ptr %8, align 8, !dbg !116
  %13 = icmp ult i64 %12, 8, !dbg !118
  br i1 %13, label %14, label %25, !dbg !119

14:                                               ; preds = %11
  %15 = load i64, ptr %8, align 8, !dbg !120
  %16 = getelementptr inbounds [8 x i32], ptr %6, i64 0, i64 %15, !dbg !122
  %17 = load i32, ptr %16, align 4, !dbg !122
  %18 = load i64, ptr %8, align 8, !dbg !123
  %19 = getelementptr inbounds [8 x i32], ptr %7, i64 0, i64 %18, !dbg !124
  %20 = load i32, ptr %19, align 4, !dbg !124
  %21 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %17, i32 noundef %20), !dbg !125
  br label %22, !dbg !126

22:                                               ; preds = %14
  %23 = load i64, ptr %8, align 8, !dbg !127
  %24 = add i64 %23, 1, !dbg !127
  store i64 %24, ptr %8, align 8, !dbg !127
  br label %11, !dbg !128, !llvm.loop !129

25:                                               ; preds = %11
  ret i32 0, !dbg !131
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

declare i32 @printf(ptr noundef, ...) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!7}
!llvm.module.flags = !{!9, !10, !11, !12, !13, !14, !15}
!llvm.ident = !{!16}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 31, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "duffs_device/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "cdfea5dd95ce514c1b8dd8fd57e1967a")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 80, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 10)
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
!17 = distinct !DISubprogram(name: "copy", scope: !2, file: !2, line: 6, type: !18, scopeLine: 6, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !7, retainedNodes: !27)
!18 = !DISubroutineType(types: !19)
!19 = !{null, !20, !22, !24}
!20 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !21, size: 64)
!21 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!22 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !23, size: 64)
!23 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !21)
!24 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !25, line: 18, baseType: !26)
!25 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!26 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!27 = !{}
!28 = !DILocalVariable(name: "dst", arg: 1, scope: !17, file: !2, line: 6, type: !20)
!29 = !DILocation(line: 6, column: 16, scope: !17)
!30 = !DILocalVariable(name: "src", arg: 2, scope: !17, file: !2, line: 6, type: !22)
!31 = !DILocation(line: 6, column: 32, scope: !17)
!32 = !DILocalVariable(name: "count", arg: 3, scope: !17, file: !2, line: 6, type: !24)
!33 = !DILocation(line: 6, column: 44, scope: !17)
!34 = !DILocalVariable(name: "n", scope: !17, file: !2, line: 7, type: !21)
!35 = !DILocation(line: 7, column: 6, scope: !17)
!36 = !DILocation(line: 7, column: 11, scope: !17)
!37 = !DILocation(line: 7, column: 17, scope: !17)
!38 = !DILocation(line: 7, column: 22, scope: !17)
!39 = !DILocation(line: 7, column: 10, scope: !17)
!40 = !DILocation(line: 8, column: 10, scope: !17)
!41 = !DILocation(line: 8, column: 16, scope: !17)
!42 = !DILocation(line: 8, column: 2, scope: !17)
!43 = !DILocation(line: 10, column: 4, scope: !44)
!44 = distinct !DILexicalBlock(scope: !17, file: !2, line: 8, column: 21)
!45 = !DILocation(line: 11, column: 18, scope: !46)
!46 = distinct !DILexicalBlock(scope: !44, file: !2, line: 10, column: 7)
!47 = !DILocation(line: 11, column: 14, scope: !46)
!48 = !DILocation(line: 11, column: 9, scope: !46)
!49 = !DILocation(line: 11, column: 12, scope: !46)
!50 = !DILocation(line: 11, column: 5, scope: !46)
!51 = !DILocation(line: 12, column: 26, scope: !46)
!52 = !DILocation(line: 12, column: 22, scope: !46)
!53 = !DILocation(line: 12, column: 17, scope: !46)
!54 = !DILocation(line: 12, column: 20, scope: !46)
!55 = !DILocation(line: 12, column: 13, scope: !46)
!56 = !DILocation(line: 13, column: 26, scope: !46)
!57 = !DILocation(line: 13, column: 22, scope: !46)
!58 = !DILocation(line: 13, column: 17, scope: !46)
!59 = !DILocation(line: 13, column: 20, scope: !46)
!60 = !DILocation(line: 13, column: 13, scope: !46)
!61 = !DILocation(line: 14, column: 26, scope: !46)
!62 = !DILocation(line: 14, column: 22, scope: !46)
!63 = !DILocation(line: 14, column: 17, scope: !46)
!64 = !DILocation(line: 14, column: 20, scope: !46)
!65 = !DILocation(line: 14, column: 13, scope: !46)
!66 = !DILocation(line: 15, column: 26, scope: !46)
!67 = !DILocation(line: 15, column: 22, scope: !46)
!68 = !DILocation(line: 15, column: 17, scope: !46)
!69 = !DILocation(line: 15, column: 20, scope: !46)
!70 = !DILocation(line: 15, column: 13, scope: !46)
!71 = !DILocation(line: 16, column: 26, scope: !46)
!72 = !DILocation(line: 16, column: 22, scope: !46)
!73 = !DILocation(line: 16, column: 17, scope: !46)
!74 = !DILocation(line: 16, column: 20, scope: !46)
!75 = !DILocation(line: 16, column: 13, scope: !46)
!76 = !DILocation(line: 17, column: 26, scope: !46)
!77 = !DILocation(line: 17, column: 22, scope: !46)
!78 = !DILocation(line: 17, column: 17, scope: !46)
!79 = !DILocation(line: 17, column: 20, scope: !46)
!80 = !DILocation(line: 17, column: 13, scope: !46)
!81 = !DILocation(line: 18, column: 26, scope: !46)
!82 = !DILocation(line: 18, column: 22, scope: !46)
!83 = !DILocation(line: 18, column: 17, scope: !46)
!84 = !DILocation(line: 18, column: 20, scope: !46)
!85 = !DILocation(line: 19, column: 4, scope: !46)
!86 = !DILocation(line: 19, column: 13, scope: !44)
!87 = !DILocation(line: 19, column: 17, scope: !44)
!88 = distinct !{!88, !43, !89, !90}
!89 = !DILocation(line: 19, column: 20, scope: !44)
!90 = !{!"llvm.loop.mustprogress"}
!91 = !DILocation(line: 21, column: 2, scope: !44)
!92 = !DILocation(line: 22, column: 1, scope: !17)
!93 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 24, type: !94, scopeLine: 24, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !7, retainedNodes: !27)
!94 = !DISubroutineType(types: !95)
!95 = !{!21, !21, !96}
!96 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !97, size: 64)
!97 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!98 = !DILocalVariable(name: "argc", arg: 1, scope: !93, file: !2, line: 24, type: !21)
!99 = !DILocation(line: 24, column: 15, scope: !93)
!100 = !DILocalVariable(name: "argv", arg: 2, scope: !93, file: !2, line: 24, type: !96)
!101 = !DILocation(line: 24, column: 27, scope: !93)
!102 = !DILocalVariable(name: "src", scope: !93, file: !2, line: 25, type: !103)
!103 = !DICompositeType(tag: DW_TAG_array_type, baseType: !21, size: 256, elements: !104)
!104 = !{!105}
!105 = !DISubrange(count: 8)
!106 = !DILocation(line: 25, column: 6, scope: !93)
!107 = !DILocalVariable(name: "dst", scope: !93, file: !2, line: 26, type: !103)
!108 = !DILocation(line: 26, column: 6, scope: !93)
!109 = !DILocation(line: 28, column: 8, scope: !93)
!110 = !DILocation(line: 28, column: 17, scope: !93)
!111 = !DILocation(line: 28, column: 2, scope: !93)
!112 = !DILocalVariable(name: "i", scope: !113, file: !2, line: 30, type: !24)
!113 = distinct !DILexicalBlock(scope: !93, file: !2, line: 30, column: 2)
!114 = !DILocation(line: 30, column: 14, scope: !113)
!115 = !DILocation(line: 30, column: 7, scope: !113)
!116 = !DILocation(line: 30, column: 21, scope: !117)
!117 = distinct !DILexicalBlock(scope: !113, file: !2, line: 30, column: 2)
!118 = !DILocation(line: 30, column: 23, scope: !117)
!119 = !DILocation(line: 30, column: 2, scope: !113)
!120 = !DILocation(line: 31, column: 28, scope: !121)
!121 = distinct !DILexicalBlock(scope: !117, file: !2, line: 30, column: 39)
!122 = !DILocation(line: 31, column: 24, scope: !121)
!123 = !DILocation(line: 31, column: 36, scope: !121)
!124 = !DILocation(line: 31, column: 32, scope: !121)
!125 = !DILocation(line: 31, column: 3, scope: !121)
!126 = !DILocation(line: 32, column: 2, scope: !121)
!127 = !DILocation(line: 30, column: 35, scope: !117)
!128 = !DILocation(line: 30, column: 2, scope: !117)
!129 = distinct !{!129, !119, !130, !90}
!130 = !DILocation(line: 32, column: 2, scope: !113)
!131 = !DILocation(line: 34, column: 2, scope: !93)
