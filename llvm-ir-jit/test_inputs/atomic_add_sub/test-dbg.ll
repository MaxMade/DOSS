; ModuleID = 'atomic_add_sub/test.c'
source_filename = "atomic_add_sub/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@counter = internal global i32 0, align 4, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !16 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !23, metadata !DIExpression()), !dbg !24
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !25, metadata !DIExpression()), !dbg !26
  call void @llvm.dbg.declare(metadata ptr %6, metadata !27, metadata !DIExpression()), !dbg !31
  store i64 0, ptr %6, align 8, !dbg !31
  call void @llvm.dbg.declare(metadata ptr %7, metadata !32, metadata !DIExpression()), !dbg !33
  store i64 0, ptr %7, align 8, !dbg !33
  call void @llvm.dbg.declare(metadata ptr %8, metadata !34, metadata !DIExpression()), !dbg !35
  store i64 0, ptr %8, align 8, !dbg !35
  call void @llvm.dbg.declare(metadata ptr %9, metadata !36, metadata !DIExpression()), !dbg !37
  store i64 0, ptr %9, align 8, !dbg !37
  %10 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !38
  %11 = icmp ne i32 %10, 0, !dbg !40
  br i1 %11, label %12, label %13, !dbg !41

12:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !42
  br label %59, !dbg !42

13:                                               ; preds = %2
  %14 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !44
  %15 = icmp ne i32 %14, 0, !dbg !46
  br i1 %15, label %16, label %17, !dbg !47

16:                                               ; preds = %13
  store i32 -1, ptr %3, align 4, !dbg !48
  br label %59, !dbg !48

17:                                               ; preds = %13
  %18 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !50
  %19 = icmp ne i32 %18, 0, !dbg !52
  br i1 %19, label %20, label %21, !dbg !53

20:                                               ; preds = %17
  store i32 -1, ptr %3, align 4, !dbg !54
  br label %59, !dbg !54

21:                                               ; preds = %17
  %22 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !56
  %23 = icmp ne i32 %22, 0, !dbg !58
  br i1 %23, label %24, label %25, !dbg !59

24:                                               ; preds = %21
  store i32 -1, ptr %3, align 4, !dbg !60
  br label %59, !dbg !60

25:                                               ; preds = %21
  %26 = load i64, ptr %6, align 8, !dbg !62
  %27 = call i32 @pthread_join(i64 noundef %26, ptr noundef null), !dbg !63
  %28 = load i64, ptr %7, align 8, !dbg !64
  %29 = call i32 @pthread_join(i64 noundef %28, ptr noundef null), !dbg !65
  %30 = load i64, ptr %8, align 8, !dbg !66
  %31 = call i32 @pthread_join(i64 noundef %30, ptr noundef null), !dbg !67
  %32 = load i64, ptr %9, align 8, !dbg !68
  %33 = call i32 @pthread_join(i64 noundef %32, ptr noundef null), !dbg !69
  %34 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @decrement, ptr noundef null) #4, !dbg !70
  %35 = icmp ne i32 %34, 0, !dbg !72
  br i1 %35, label %36, label %37, !dbg !73

36:                                               ; preds = %25
  store i32 -1, ptr %3, align 4, !dbg !74
  br label %59, !dbg !74

37:                                               ; preds = %25
  %38 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @decrement, ptr noundef null) #4, !dbg !76
  %39 = icmp ne i32 %38, 0, !dbg !78
  br i1 %39, label %40, label %41, !dbg !79

40:                                               ; preds = %37
  store i32 -1, ptr %3, align 4, !dbg !80
  br label %59, !dbg !80

41:                                               ; preds = %37
  %42 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @decrement, ptr noundef null) #4, !dbg !82
  %43 = icmp ne i32 %42, 0, !dbg !84
  br i1 %43, label %44, label %45, !dbg !85

44:                                               ; preds = %41
  store i32 -1, ptr %3, align 4, !dbg !86
  br label %59, !dbg !86

45:                                               ; preds = %41
  %46 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @decrement, ptr noundef null) #4, !dbg !88
  %47 = icmp ne i32 %46, 0, !dbg !90
  br i1 %47, label %48, label %49, !dbg !91

48:                                               ; preds = %45
  store i32 -1, ptr %3, align 4, !dbg !92
  br label %59, !dbg !92

49:                                               ; preds = %45
  %50 = load i64, ptr %6, align 8, !dbg !94
  %51 = call i32 @pthread_join(i64 noundef %50, ptr noundef null), !dbg !95
  %52 = load i64, ptr %7, align 8, !dbg !96
  %53 = call i32 @pthread_join(i64 noundef %52, ptr noundef null), !dbg !97
  %54 = load i64, ptr %8, align 8, !dbg !98
  %55 = call i32 @pthread_join(i64 noundef %54, ptr noundef null), !dbg !99
  %56 = load i64, ptr %9, align 8, !dbg !100
  %57 = call i32 @pthread_join(i64 noundef %56, ptr noundef null), !dbg !101
  %58 = load i32, ptr @counter, align 4, !dbg !102
  store i32 %58, ptr %3, align 4, !dbg !103
  br label %59, !dbg !103

59:                                               ; preds = %49, %48, %44, %40, %36, %24, %20, %16, %12
  %60 = load i32, ptr %3, align 4, !dbg !104
  ret i32 %60, !dbg !104
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @increment(ptr noundef %0) #0 !dbg !105 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !108, metadata !DIExpression()), !dbg !109
  call void @llvm.dbg.declare(metadata ptr %3, metadata !110, metadata !DIExpression()), !dbg !112
  store i32 0, ptr %3, align 4, !dbg !112
  br label %6, !dbg !113

6:                                                ; preds = %13, %1
  %7 = load i32, ptr %3, align 4, !dbg !114
  %8 = icmp slt i32 %7, 1001, !dbg !116
  br i1 %8, label %9, label %16, !dbg !117

9:                                                ; preds = %6
  store i32 1, ptr %4, align 4, !dbg !118
  %10 = load i32, ptr %4, align 4, !dbg !118
  %11 = atomicrmw add ptr @counter, i32 %10 seq_cst, align 4, !dbg !118
  store i32 %11, ptr %5, align 4, !dbg !118
  %12 = load i32, ptr %5, align 4, !dbg !118
  br label %13, !dbg !120

13:                                               ; preds = %9
  %14 = load i32, ptr %3, align 4, !dbg !121
  %15 = add nsw i32 %14, 1, !dbg !121
  store i32 %15, ptr %3, align 4, !dbg !121
  br label %6, !dbg !122, !llvm.loop !123

16:                                               ; preds = %6
  ret ptr null, !dbg !126
}

declare i32 @pthread_join(i64 noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @decrement(ptr noundef %0) #0 !dbg !127 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !128, metadata !DIExpression()), !dbg !129
  call void @llvm.dbg.declare(metadata ptr %3, metadata !130, metadata !DIExpression()), !dbg !132
  store i32 0, ptr %3, align 4, !dbg !132
  br label %6, !dbg !133

6:                                                ; preds = %13, %1
  %7 = load i32, ptr %3, align 4, !dbg !134
  %8 = icmp slt i32 %7, 1000, !dbg !136
  br i1 %8, label %9, label %16, !dbg !137

9:                                                ; preds = %6
  store i32 1, ptr %4, align 4, !dbg !138
  %10 = load i32, ptr %4, align 4, !dbg !138
  %11 = atomicrmw sub ptr @counter, i32 %10 seq_cst, align 4, !dbg !138
  store i32 %11, ptr %5, align 4, !dbg !138
  %12 = load i32, ptr %5, align 4, !dbg !138
  br label %13, !dbg !140

13:                                               ; preds = %9
  %14 = load i32, ptr %3, align 4, !dbg !141
  %15 = add nsw i32 %14, 1, !dbg !141
  store i32 %15, ptr %3, align 4, !dbg !141
  br label %6, !dbg !142, !llvm.loop !143

16:                                               ; preds = %6
  ret ptr null, !dbg !145
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!8, !9, !10, !11, !12, !13, !14}
!llvm.ident = !{!15}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "counter", scope: !2, file: !3, line: 8, type: !7, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !6, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "atomic_add_sub/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "02dcd7bb0c203716f91f1ca74eb1fdc5")
!4 = !{!5}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!6 = !{!0}
!7 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!8 = !{i32 7, !"Dwarf Version", i32 5}
!9 = !{i32 2, !"Debug Info Version", i32 3}
!10 = !{i32 1, !"wchar_size", i32 4}
!11 = !{i32 8, !"PIC Level", i32 2}
!12 = !{i32 7, !"PIE Level", i32 2}
!13 = !{i32 7, !"uwtable", i32 2}
!14 = !{i32 7, !"frame-pointer", i32 2}
!15 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!16 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 26, type: !17, scopeLine: 27, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !22)
!17 = !DISubroutineType(types: !18)
!18 = !{!7, !7, !19}
!19 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !20, size: 64)
!20 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !21, size: 64)
!21 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!22 = !{}
!23 = !DILocalVariable(name: "argc", arg: 1, scope: !16, file: !3, line: 26, type: !7)
!24 = !DILocation(line: 26, column: 15, scope: !16)
!25 = !DILocalVariable(name: "argv", arg: 2, scope: !16, file: !3, line: 26, type: !19)
!26 = !DILocation(line: 26, column: 27, scope: !16)
!27 = !DILocalVariable(name: "tid_0", scope: !16, file: !3, line: 28, type: !28)
!28 = !DIDerivedType(tag: DW_TAG_typedef, name: "pthread_t", file: !29, line: 27, baseType: !30)
!29 = !DIFile(filename: "/usr/include/bits/pthreadtypes.h", directory: "", checksumkind: CSK_MD5, checksum: "cbf5435bd7bfed052b1a09633f314dde")
!30 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!31 = !DILocation(line: 28, column: 12, scope: !16)
!32 = !DILocalVariable(name: "tid_1", scope: !16, file: !3, line: 29, type: !28)
!33 = !DILocation(line: 29, column: 12, scope: !16)
!34 = !DILocalVariable(name: "tid_2", scope: !16, file: !3, line: 30, type: !28)
!35 = !DILocation(line: 30, column: 12, scope: !16)
!36 = !DILocalVariable(name: "tid_3", scope: !16, file: !3, line: 31, type: !28)
!37 = !DILocation(line: 31, column: 12, scope: !16)
!38 = !DILocation(line: 33, column: 6, scope: !39)
!39 = distinct !DILexicalBlock(scope: !16, file: !3, line: 33, column: 6)
!40 = !DILocation(line: 33, column: 52, scope: !39)
!41 = !DILocation(line: 33, column: 6, scope: !16)
!42 = !DILocation(line: 34, column: 3, scope: !43)
!43 = distinct !DILexicalBlock(scope: !39, file: !3, line: 33, column: 58)
!44 = !DILocation(line: 36, column: 6, scope: !45)
!45 = distinct !DILexicalBlock(scope: !16, file: !3, line: 36, column: 6)
!46 = !DILocation(line: 36, column: 52, scope: !45)
!47 = !DILocation(line: 36, column: 6, scope: !16)
!48 = !DILocation(line: 37, column: 3, scope: !49)
!49 = distinct !DILexicalBlock(scope: !45, file: !3, line: 36, column: 58)
!50 = !DILocation(line: 39, column: 6, scope: !51)
!51 = distinct !DILexicalBlock(scope: !16, file: !3, line: 39, column: 6)
!52 = !DILocation(line: 39, column: 52, scope: !51)
!53 = !DILocation(line: 39, column: 6, scope: !16)
!54 = !DILocation(line: 40, column: 3, scope: !55)
!55 = distinct !DILexicalBlock(scope: !51, file: !3, line: 39, column: 58)
!56 = !DILocation(line: 42, column: 6, scope: !57)
!57 = distinct !DILexicalBlock(scope: !16, file: !3, line: 42, column: 6)
!58 = !DILocation(line: 42, column: 52, scope: !57)
!59 = !DILocation(line: 42, column: 6, scope: !16)
!60 = !DILocation(line: 43, column: 3, scope: !61)
!61 = distinct !DILexicalBlock(scope: !57, file: !3, line: 42, column: 58)
!62 = !DILocation(line: 46, column: 15, scope: !16)
!63 = !DILocation(line: 46, column: 2, scope: !16)
!64 = !DILocation(line: 47, column: 15, scope: !16)
!65 = !DILocation(line: 47, column: 2, scope: !16)
!66 = !DILocation(line: 48, column: 15, scope: !16)
!67 = !DILocation(line: 48, column: 2, scope: !16)
!68 = !DILocation(line: 49, column: 15, scope: !16)
!69 = !DILocation(line: 49, column: 2, scope: !16)
!70 = !DILocation(line: 51, column: 6, scope: !71)
!71 = distinct !DILexicalBlock(scope: !16, file: !3, line: 51, column: 6)
!72 = !DILocation(line: 51, column: 52, scope: !71)
!73 = !DILocation(line: 51, column: 6, scope: !16)
!74 = !DILocation(line: 52, column: 3, scope: !75)
!75 = distinct !DILexicalBlock(scope: !71, file: !3, line: 51, column: 58)
!76 = !DILocation(line: 54, column: 6, scope: !77)
!77 = distinct !DILexicalBlock(scope: !16, file: !3, line: 54, column: 6)
!78 = !DILocation(line: 54, column: 52, scope: !77)
!79 = !DILocation(line: 54, column: 6, scope: !16)
!80 = !DILocation(line: 55, column: 3, scope: !81)
!81 = distinct !DILexicalBlock(scope: !77, file: !3, line: 54, column: 58)
!82 = !DILocation(line: 57, column: 6, scope: !83)
!83 = distinct !DILexicalBlock(scope: !16, file: !3, line: 57, column: 6)
!84 = !DILocation(line: 57, column: 52, scope: !83)
!85 = !DILocation(line: 57, column: 6, scope: !16)
!86 = !DILocation(line: 58, column: 3, scope: !87)
!87 = distinct !DILexicalBlock(scope: !83, file: !3, line: 57, column: 58)
!88 = !DILocation(line: 60, column: 6, scope: !89)
!89 = distinct !DILexicalBlock(scope: !16, file: !3, line: 60, column: 6)
!90 = !DILocation(line: 60, column: 52, scope: !89)
!91 = !DILocation(line: 60, column: 6, scope: !16)
!92 = !DILocation(line: 61, column: 3, scope: !93)
!93 = distinct !DILexicalBlock(scope: !89, file: !3, line: 60, column: 58)
!94 = !DILocation(line: 64, column: 15, scope: !16)
!95 = !DILocation(line: 64, column: 2, scope: !16)
!96 = !DILocation(line: 65, column: 15, scope: !16)
!97 = !DILocation(line: 65, column: 2, scope: !16)
!98 = !DILocation(line: 66, column: 15, scope: !16)
!99 = !DILocation(line: 66, column: 2, scope: !16)
!100 = !DILocation(line: 67, column: 15, scope: !16)
!101 = !DILocation(line: 67, column: 2, scope: !16)
!102 = !DILocation(line: 69, column: 9, scope: !16)
!103 = !DILocation(line: 69, column: 2, scope: !16)
!104 = !DILocation(line: 70, column: 1, scope: !16)
!105 = distinct !DISubprogram(name: "increment", scope: !3, file: !3, line: 10, type: !106, scopeLine: 10, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !22)
!106 = !DISubroutineType(types: !107)
!107 = !{!5, !5}
!108 = !DILocalVariable(name: "arg", arg: 1, scope: !105, file: !3, line: 10, type: !5)
!109 = !DILocation(line: 10, column: 30, scope: !105)
!110 = !DILocalVariable(name: "i", scope: !111, file: !3, line: 11, type: !7)
!111 = distinct !DILexicalBlock(scope: !105, file: !3, line: 11, column: 2)
!112 = !DILocation(line: 11, column: 11, scope: !111)
!113 = !DILocation(line: 11, column: 7, scope: !111)
!114 = !DILocation(line: 11, column: 18, scope: !115)
!115 = distinct !DILexicalBlock(scope: !111, file: !3, line: 11, column: 2)
!116 = !DILocation(line: 11, column: 20, scope: !115)
!117 = !DILocation(line: 11, column: 2, scope: !111)
!118 = !DILocation(line: 12, column: 3, scope: !119)
!119 = distinct !DILexicalBlock(scope: !115, file: !3, line: 11, column: 38)
!120 = !DILocation(line: 13, column: 2, scope: !119)
!121 = !DILocation(line: 11, column: 34, scope: !115)
!122 = !DILocation(line: 11, column: 2, scope: !115)
!123 = distinct !{!123, !117, !124, !125}
!124 = !DILocation(line: 13, column: 2, scope: !111)
!125 = !{!"llvm.loop.mustprogress"}
!126 = !DILocation(line: 15, column: 2, scope: !105)
!127 = distinct !DISubprogram(name: "decrement", scope: !3, file: !3, line: 18, type: !106, scopeLine: 18, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !22)
!128 = !DILocalVariable(name: "arg", arg: 1, scope: !127, file: !3, line: 18, type: !5)
!129 = !DILocation(line: 18, column: 30, scope: !127)
!130 = !DILocalVariable(name: "i", scope: !131, file: !3, line: 19, type: !7)
!131 = distinct !DILexicalBlock(scope: !127, file: !3, line: 19, column: 2)
!132 = !DILocation(line: 19, column: 11, scope: !131)
!133 = !DILocation(line: 19, column: 7, scope: !131)
!134 = !DILocation(line: 19, column: 18, scope: !135)
!135 = distinct !DILexicalBlock(scope: !131, file: !3, line: 19, column: 2)
!136 = !DILocation(line: 19, column: 20, scope: !135)
!137 = !DILocation(line: 19, column: 2, scope: !131)
!138 = !DILocation(line: 20, column: 3, scope: !139)
!139 = distinct !DILexicalBlock(scope: !135, file: !3, line: 19, column: 38)
!140 = !DILocation(line: 21, column: 2, scope: !139)
!141 = !DILocation(line: 19, column: 34, scope: !135)
!142 = !DILocation(line: 19, column: 2, scope: !135)
!143 = distinct !{!143, !137, !144, !125}
!144 = !DILocation(line: 21, column: 2, scope: !131)
!145 = !DILocation(line: 23, column: 2, scope: !127)
