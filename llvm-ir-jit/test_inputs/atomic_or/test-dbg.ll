; ModuleID = 'atomic_or/test.c'
source_filename = "atomic_or/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.range = type { i32, i32 }

@__const.main.r0 = private unnamed_addr constant %struct.range { i32 0, i32 1 }, align 4
@__const.main.r1 = private unnamed_addr constant %struct.range { i32 2, i32 3 }, align 4
@__const.main.r2 = private unnamed_addr constant %struct.range { i32 4, i32 5 }, align 4
@__const.main.r3 = private unnamed_addr constant %struct.range { i32 6, i32 6 }, align 4
@counter = internal global i32 0, align 4, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !22 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  %10 = alloca %struct.range, align 4
  %11 = alloca %struct.range, align 4
  %12 = alloca %struct.range, align 4
  %13 = alloca %struct.range, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  call void @llvm.dbg.declare(metadata ptr %6, metadata !33, metadata !DIExpression()), !dbg !37
  store i64 0, ptr %6, align 8, !dbg !37
  call void @llvm.dbg.declare(metadata ptr %7, metadata !38, metadata !DIExpression()), !dbg !39
  store i64 0, ptr %7, align 8, !dbg !39
  call void @llvm.dbg.declare(metadata ptr %8, metadata !40, metadata !DIExpression()), !dbg !41
  store i64 0, ptr %8, align 8, !dbg !41
  call void @llvm.dbg.declare(metadata ptr %9, metadata !42, metadata !DIExpression()), !dbg !43
  store i64 0, ptr %9, align 8, !dbg !43
  call void @llvm.dbg.declare(metadata ptr %10, metadata !44, metadata !DIExpression()), !dbg !45
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %10, ptr align 4 @__const.main.r0, i64 8, i1 false), !dbg !45
  %14 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @or, ptr noundef %10) #5, !dbg !46
  %15 = icmp ne i32 %14, 0, !dbg !48
  br i1 %15, label %16, label %17, !dbg !49

16:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !50
  br label %39, !dbg !50

17:                                               ; preds = %2
  call void @llvm.dbg.declare(metadata ptr %11, metadata !52, metadata !DIExpression()), !dbg !53
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %11, ptr align 4 @__const.main.r1, i64 8, i1 false), !dbg !53
  %18 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @or, ptr noundef %11) #5, !dbg !54
  %19 = icmp ne i32 %18, 0, !dbg !56
  br i1 %19, label %20, label %21, !dbg !57

20:                                               ; preds = %17
  store i32 -1, ptr %3, align 4, !dbg !58
  br label %39, !dbg !58

21:                                               ; preds = %17
  call void @llvm.dbg.declare(metadata ptr %12, metadata !60, metadata !DIExpression()), !dbg !61
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %12, ptr align 4 @__const.main.r2, i64 8, i1 false), !dbg !61
  %22 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @or, ptr noundef %12) #5, !dbg !62
  %23 = icmp ne i32 %22, 0, !dbg !64
  br i1 %23, label %24, label %25, !dbg !65

24:                                               ; preds = %21
  store i32 -1, ptr %3, align 4, !dbg !66
  br label %39, !dbg !66

25:                                               ; preds = %21
  call void @llvm.dbg.declare(metadata ptr %13, metadata !68, metadata !DIExpression()), !dbg !69
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %13, ptr align 4 @__const.main.r3, i64 8, i1 false), !dbg !69
  %26 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @or, ptr noundef %13) #5, !dbg !70
  %27 = icmp ne i32 %26, 0, !dbg !72
  br i1 %27, label %28, label %29, !dbg !73

28:                                               ; preds = %25
  store i32 -1, ptr %3, align 4, !dbg !74
  br label %39, !dbg !74

29:                                               ; preds = %25
  %30 = load i64, ptr %6, align 8, !dbg !76
  %31 = call i32 @pthread_join(i64 noundef %30, ptr noundef null), !dbg !77
  %32 = load i64, ptr %7, align 8, !dbg !78
  %33 = call i32 @pthread_join(i64 noundef %32, ptr noundef null), !dbg !79
  %34 = load i64, ptr %8, align 8, !dbg !80
  %35 = call i32 @pthread_join(i64 noundef %34, ptr noundef null), !dbg !81
  %36 = load i64, ptr %9, align 8, !dbg !82
  %37 = call i32 @pthread_join(i64 noundef %36, ptr noundef null), !dbg !83
  %38 = load volatile i32, ptr @counter, align 4, !dbg !84
  store i32 %38, ptr %3, align 4, !dbg !85
  br label %39, !dbg !85

39:                                               ; preds = %29, %28, %24, %20, %16
  %40 = load i32, ptr %3, align 4, !dbg !86
  ret i32 %40, !dbg !86
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @or(ptr noundef %0) #0 !dbg !87 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !90, metadata !DIExpression()), !dbg !91
  call void @llvm.dbg.declare(metadata ptr %3, metadata !92, metadata !DIExpression()), !dbg !93
  %7 = load ptr, ptr %2, align 8, !dbg !94
  store ptr %7, ptr %3, align 8, !dbg !93
  call void @llvm.dbg.declare(metadata ptr %4, metadata !95, metadata !DIExpression()), !dbg !97
  %8 = load ptr, ptr %3, align 8, !dbg !98
  %9 = getelementptr inbounds %struct.range, ptr %8, i32 0, i32 0, !dbg !99
  %10 = load i32, ptr %9, align 4, !dbg !99
  store i32 %10, ptr %4, align 4, !dbg !97
  br label %11, !dbg !100

11:                                               ; preds = %23, %1
  %12 = load i32, ptr %4, align 4, !dbg !101
  %13 = load ptr, ptr %3, align 8, !dbg !103
  %14 = getelementptr inbounds %struct.range, ptr %13, i32 0, i32 1, !dbg !104
  %15 = load i32, ptr %14, align 4, !dbg !104
  %16 = icmp sle i32 %12, %15, !dbg !105
  br i1 %16, label %17, label %26, !dbg !106

17:                                               ; preds = %11
  %18 = load i32, ptr %4, align 4, !dbg !107
  %19 = shl i32 1, %18, !dbg !109
  store i32 %19, ptr %5, align 4, !dbg !110
  %20 = load i32, ptr %5, align 4, !dbg !110
  %21 = atomicrmw volatile or ptr @counter, i32 %20 monotonic, align 4, !dbg !110
  store i32 %21, ptr %6, align 4, !dbg !110
  %22 = load i32, ptr %6, align 4, !dbg !110
  br label %23, !dbg !111

23:                                               ; preds = %17
  %24 = load i32, ptr %4, align 4, !dbg !112
  %25 = add nsw i32 %24, 1, !dbg !112
  store i32 %25, ptr %4, align 4, !dbg !112
  br label %11, !dbg !113, !llvm.loop !114

26:                                               ; preds = %11
  ret ptr null, !dbg !117
}

declare i32 @pthread_join(i64 noundef, ptr noundef) #4

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!14, !15, !16, !17, !18, !19, !20}
!llvm.ident = !{!21}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "counter", scope: !2, file: !3, line: 5, type: !13, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !12, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "atomic_or/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "46ecc93503b9e57c4d00ff8bfad9d3f1")
!4 = !{!5, !11}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !6, size: 64)
!6 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "range", file: !3, line: 7, size: 64, elements: !7)
!7 = !{!8, !10}
!8 = !DIDerivedType(tag: DW_TAG_member, name: "from", scope: !6, file: !3, line: 8, baseType: !9, size: 32)
!9 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!10 = !DIDerivedType(tag: DW_TAG_member, name: "to", scope: !6, file: !3, line: 9, baseType: !9, size: 32, offset: 32)
!11 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!12 = !{!0}
!13 = !DIDerivedType(tag: DW_TAG_volatile_type, baseType: !9)
!14 = !{i32 7, !"Dwarf Version", i32 5}
!15 = !{i32 2, !"Debug Info Version", i32 3}
!16 = !{i32 1, !"wchar_size", i32 4}
!17 = !{i32 8, !"PIC Level", i32 2}
!18 = !{i32 7, !"PIE Level", i32 2}
!19 = !{i32 7, !"uwtable", i32 2}
!20 = !{i32 7, !"frame-pointer", i32 2}
!21 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!22 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 21, type: !23, scopeLine: 22, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !28)
!23 = !DISubroutineType(types: !24)
!24 = !{!9, !9, !25}
!25 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !26, size: 64)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!28 = !{}
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !22, file: !3, line: 21, type: !9)
!30 = !DILocation(line: 21, column: 15, scope: !22)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !22, file: !3, line: 21, type: !25)
!32 = !DILocation(line: 21, column: 27, scope: !22)
!33 = !DILocalVariable(name: "tid_0", scope: !22, file: !3, line: 23, type: !34)
!34 = !DIDerivedType(tag: DW_TAG_typedef, name: "pthread_t", file: !35, line: 27, baseType: !36)
!35 = !DIFile(filename: "/usr/include/bits/pthreadtypes.h", directory: "", checksumkind: CSK_MD5, checksum: "cbf5435bd7bfed052b1a09633f314dde")
!36 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!37 = !DILocation(line: 23, column: 12, scope: !22)
!38 = !DILocalVariable(name: "tid_1", scope: !22, file: !3, line: 24, type: !34)
!39 = !DILocation(line: 24, column: 12, scope: !22)
!40 = !DILocalVariable(name: "tid_2", scope: !22, file: !3, line: 25, type: !34)
!41 = !DILocation(line: 25, column: 12, scope: !22)
!42 = !DILocalVariable(name: "tid_3", scope: !22, file: !3, line: 26, type: !34)
!43 = !DILocation(line: 26, column: 12, scope: !22)
!44 = !DILocalVariable(name: "r0", scope: !22, file: !3, line: 28, type: !6)
!45 = !DILocation(line: 28, column: 15, scope: !22)
!46 = !DILocation(line: 29, column: 6, scope: !47)
!47 = distinct !DILexicalBlock(scope: !22, file: !3, line: 29, column: 6)
!48 = !DILocation(line: 29, column: 44, scope: !47)
!49 = !DILocation(line: 29, column: 6, scope: !22)
!50 = !DILocation(line: 30, column: 3, scope: !51)
!51 = distinct !DILexicalBlock(scope: !47, file: !3, line: 29, column: 50)
!52 = !DILocalVariable(name: "r1", scope: !22, file: !3, line: 32, type: !6)
!53 = !DILocation(line: 32, column: 15, scope: !22)
!54 = !DILocation(line: 33, column: 6, scope: !55)
!55 = distinct !DILexicalBlock(scope: !22, file: !3, line: 33, column: 6)
!56 = !DILocation(line: 33, column: 44, scope: !55)
!57 = !DILocation(line: 33, column: 6, scope: !22)
!58 = !DILocation(line: 34, column: 3, scope: !59)
!59 = distinct !DILexicalBlock(scope: !55, file: !3, line: 33, column: 50)
!60 = !DILocalVariable(name: "r2", scope: !22, file: !3, line: 36, type: !6)
!61 = !DILocation(line: 36, column: 15, scope: !22)
!62 = !DILocation(line: 37, column: 6, scope: !63)
!63 = distinct !DILexicalBlock(scope: !22, file: !3, line: 37, column: 6)
!64 = !DILocation(line: 37, column: 44, scope: !63)
!65 = !DILocation(line: 37, column: 6, scope: !22)
!66 = !DILocation(line: 38, column: 3, scope: !67)
!67 = distinct !DILexicalBlock(scope: !63, file: !3, line: 37, column: 50)
!68 = !DILocalVariable(name: "r3", scope: !22, file: !3, line: 40, type: !6)
!69 = !DILocation(line: 40, column: 15, scope: !22)
!70 = !DILocation(line: 41, column: 6, scope: !71)
!71 = distinct !DILexicalBlock(scope: !22, file: !3, line: 41, column: 6)
!72 = !DILocation(line: 41, column: 44, scope: !71)
!73 = !DILocation(line: 41, column: 6, scope: !22)
!74 = !DILocation(line: 42, column: 3, scope: !75)
!75 = distinct !DILexicalBlock(scope: !71, file: !3, line: 41, column: 50)
!76 = !DILocation(line: 45, column: 15, scope: !22)
!77 = !DILocation(line: 45, column: 2, scope: !22)
!78 = !DILocation(line: 46, column: 15, scope: !22)
!79 = !DILocation(line: 46, column: 2, scope: !22)
!80 = !DILocation(line: 47, column: 15, scope: !22)
!81 = !DILocation(line: 47, column: 2, scope: !22)
!82 = !DILocation(line: 48, column: 15, scope: !22)
!83 = !DILocation(line: 48, column: 2, scope: !22)
!84 = !DILocation(line: 50, column: 9, scope: !22)
!85 = !DILocation(line: 50, column: 2, scope: !22)
!86 = !DILocation(line: 51, column: 1, scope: !22)
!87 = distinct !DISubprogram(name: "or", scope: !3, file: !3, line: 12, type: !88, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !28)
!88 = !DISubroutineType(types: !89)
!89 = !{!11, !11}
!90 = !DILocalVariable(name: "arg", arg: 1, scope: !87, file: !3, line: 12, type: !11)
!91 = !DILocation(line: 12, column: 23, scope: !87)
!92 = !DILocalVariable(name: "r", scope: !87, file: !3, line: 13, type: !5)
!93 = !DILocation(line: 13, column: 16, scope: !87)
!94 = !DILocation(line: 13, column: 37, scope: !87)
!95 = !DILocalVariable(name: "i", scope: !96, file: !3, line: 14, type: !9)
!96 = distinct !DILexicalBlock(scope: !87, file: !3, line: 14, column: 2)
!97 = !DILocation(line: 14, column: 11, scope: !96)
!98 = !DILocation(line: 14, column: 15, scope: !96)
!99 = !DILocation(line: 14, column: 18, scope: !96)
!100 = !DILocation(line: 14, column: 7, scope: !96)
!101 = !DILocation(line: 14, column: 24, scope: !102)
!102 = distinct !DILexicalBlock(scope: !96, file: !3, line: 14, column: 2)
!103 = !DILocation(line: 14, column: 29, scope: !102)
!104 = !DILocation(line: 14, column: 32, scope: !102)
!105 = !DILocation(line: 14, column: 26, scope: !102)
!106 = !DILocation(line: 14, column: 2, scope: !96)
!107 = !DILocation(line: 15, column: 36, scope: !108)
!108 = distinct !DILexicalBlock(scope: !102, file: !3, line: 14, column: 41)
!109 = !DILocation(line: 15, column: 33, scope: !108)
!110 = !DILocation(line: 15, column: 3, scope: !108)
!111 = !DILocation(line: 16, column: 2, scope: !108)
!112 = !DILocation(line: 14, column: 37, scope: !102)
!113 = !DILocation(line: 14, column: 2, scope: !102)
!114 = distinct !{!114, !106, !115, !116}
!115 = !DILocation(line: 16, column: 2, scope: !96)
!116 = !{!"llvm.loop.mustprogress"}
!117 = !DILocation(line: 18, column: 2, scope: !87)
