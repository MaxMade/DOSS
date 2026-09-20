; ModuleID = 'atomic_and/test.c'
source_filename = "atomic_and/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.range = type { i32, i32 }

@__const.main.r0 = private unnamed_addr constant %struct.range { i32 0, i32 1 }, align 4
@__const.main.r1 = private unnamed_addr constant %struct.range { i32 2, i32 3 }, align 4
@__const.main.r2 = private unnamed_addr constant %struct.range { i32 4, i32 5 }, align 4
@__const.main.r3 = private unnamed_addr constant %struct.range { i32 6, i32 6 }, align 4
@counter = internal global i32 -1, align 4, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !23 {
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
  call void @llvm.dbg.declare(metadata ptr %4, metadata !30, metadata !DIExpression()), !dbg !31
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !32, metadata !DIExpression()), !dbg !33
  call void @llvm.dbg.declare(metadata ptr %6, metadata !34, metadata !DIExpression()), !dbg !38
  store i64 0, ptr %6, align 8, !dbg !38
  call void @llvm.dbg.declare(metadata ptr %7, metadata !39, metadata !DIExpression()), !dbg !40
  store i64 0, ptr %7, align 8, !dbg !40
  call void @llvm.dbg.declare(metadata ptr %8, metadata !41, metadata !DIExpression()), !dbg !42
  store i64 0, ptr %8, align 8, !dbg !42
  call void @llvm.dbg.declare(metadata ptr %9, metadata !43, metadata !DIExpression()), !dbg !44
  store i64 0, ptr %9, align 8, !dbg !44
  call void @llvm.dbg.declare(metadata ptr %10, metadata !45, metadata !DIExpression()), !dbg !46
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %10, ptr align 4 @__const.main.r0, i64 8, i1 false), !dbg !46
  %14 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @or, ptr noundef %10) #5, !dbg !47
  %15 = icmp ne i32 %14, 0, !dbg !49
  br i1 %15, label %16, label %17, !dbg !50

16:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !51
  br label %39, !dbg !51

17:                                               ; preds = %2
  call void @llvm.dbg.declare(metadata ptr %11, metadata !53, metadata !DIExpression()), !dbg !54
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %11, ptr align 4 @__const.main.r1, i64 8, i1 false), !dbg !54
  %18 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @or, ptr noundef %11) #5, !dbg !55
  %19 = icmp ne i32 %18, 0, !dbg !57
  br i1 %19, label %20, label %21, !dbg !58

20:                                               ; preds = %17
  store i32 -1, ptr %3, align 4, !dbg !59
  br label %39, !dbg !59

21:                                               ; preds = %17
  call void @llvm.dbg.declare(metadata ptr %12, metadata !61, metadata !DIExpression()), !dbg !62
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %12, ptr align 4 @__const.main.r2, i64 8, i1 false), !dbg !62
  %22 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @or, ptr noundef %12) #5, !dbg !63
  %23 = icmp ne i32 %22, 0, !dbg !65
  br i1 %23, label %24, label %25, !dbg !66

24:                                               ; preds = %21
  store i32 -1, ptr %3, align 4, !dbg !67
  br label %39, !dbg !67

25:                                               ; preds = %21
  call void @llvm.dbg.declare(metadata ptr %13, metadata !69, metadata !DIExpression()), !dbg !70
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %13, ptr align 4 @__const.main.r3, i64 8, i1 false), !dbg !70
  %26 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @or, ptr noundef %13) #5, !dbg !71
  %27 = icmp ne i32 %26, 0, !dbg !73
  br i1 %27, label %28, label %29, !dbg !74

28:                                               ; preds = %25
  store i32 -1, ptr %3, align 4, !dbg !75
  br label %39, !dbg !75

29:                                               ; preds = %25
  %30 = load i64, ptr %6, align 8, !dbg !77
  %31 = call i32 @pthread_join(i64 noundef %30, ptr noundef null), !dbg !78
  %32 = load i64, ptr %7, align 8, !dbg !79
  %33 = call i32 @pthread_join(i64 noundef %32, ptr noundef null), !dbg !80
  %34 = load i64, ptr %8, align 8, !dbg !81
  %35 = call i32 @pthread_join(i64 noundef %34, ptr noundef null), !dbg !82
  %36 = load i64, ptr %9, align 8, !dbg !83
  %37 = call i32 @pthread_join(i64 noundef %36, ptr noundef null), !dbg !84
  %38 = load volatile i32, ptr @counter, align 4, !dbg !85
  store i32 %38, ptr %3, align 4, !dbg !86
  br label %39, !dbg !86

39:                                               ; preds = %29, %28, %24, %20, %16
  %40 = load i32, ptr %3, align 4, !dbg !87
  ret i32 %40, !dbg !87
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @or(ptr noundef %0) #0 !dbg !88 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !91, metadata !DIExpression()), !dbg !92
  call void @llvm.dbg.declare(metadata ptr %3, metadata !93, metadata !DIExpression()), !dbg !94
  %7 = load ptr, ptr %2, align 8, !dbg !95
  store ptr %7, ptr %3, align 8, !dbg !94
  call void @llvm.dbg.declare(metadata ptr %4, metadata !96, metadata !DIExpression()), !dbg !98
  %8 = load ptr, ptr %3, align 8, !dbg !99
  %9 = getelementptr inbounds %struct.range, ptr %8, i32 0, i32 0, !dbg !100
  %10 = load i32, ptr %9, align 4, !dbg !100
  store i32 %10, ptr %4, align 4, !dbg !98
  br label %11, !dbg !101

11:                                               ; preds = %24, %1
  %12 = load i32, ptr %4, align 4, !dbg !102
  %13 = load ptr, ptr %3, align 8, !dbg !104
  %14 = getelementptr inbounds %struct.range, ptr %13, i32 0, i32 1, !dbg !105
  %15 = load i32, ptr %14, align 4, !dbg !105
  %16 = icmp sle i32 %12, %15, !dbg !106
  br i1 %16, label %17, label %27, !dbg !107

17:                                               ; preds = %11
  %18 = load i32, ptr %4, align 4, !dbg !108
  %19 = shl i32 1, %18, !dbg !110
  %20 = xor i32 %19, -1, !dbg !111
  store i32 %20, ptr %5, align 4, !dbg !112
  %21 = load i32, ptr %5, align 4, !dbg !112
  %22 = atomicrmw volatile and ptr @counter, i32 %21 monotonic, align 4, !dbg !112
  store i32 %22, ptr %6, align 4, !dbg !112
  %23 = load i32, ptr %6, align 4, !dbg !112
  br label %24, !dbg !113

24:                                               ; preds = %17
  %25 = load i32, ptr %4, align 4, !dbg !114
  %26 = add nsw i32 %25, 1, !dbg !114
  store i32 %26, ptr %4, align 4, !dbg !114
  br label %11, !dbg !115, !llvm.loop !116

27:                                               ; preds = %11
  ret ptr null, !dbg !119
}

declare i32 @pthread_join(i64 noundef, ptr noundef) #4

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!15, !16, !17, !18, !19, !20, !21}
!llvm.ident = !{!22}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "counter", scope: !2, file: !3, line: 5, type: !13, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !12, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "atomic_and/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "b9a2a9a31ed04223e29988b06b600151")
!4 = !{!5, !11}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !6, size: 64)
!6 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "range", file: !3, line: 7, size: 64, elements: !7)
!7 = !{!8, !10}
!8 = !DIDerivedType(tag: DW_TAG_member, name: "from", scope: !6, file: !3, line: 8, baseType: !9, size: 32)
!9 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!10 = !DIDerivedType(tag: DW_TAG_member, name: "to", scope: !6, file: !3, line: 9, baseType: !9, size: 32, offset: 32)
!11 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!12 = !{!0}
!13 = !DIDerivedType(tag: DW_TAG_volatile_type, baseType: !14)
!14 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!15 = !{i32 7, !"Dwarf Version", i32 5}
!16 = !{i32 2, !"Debug Info Version", i32 3}
!17 = !{i32 1, !"wchar_size", i32 4}
!18 = !{i32 8, !"PIC Level", i32 2}
!19 = !{i32 7, !"PIE Level", i32 2}
!20 = !{i32 7, !"uwtable", i32 2}
!21 = !{i32 7, !"frame-pointer", i32 2}
!22 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!23 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 21, type: !24, scopeLine: 22, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !29)
!24 = !DISubroutineType(types: !25)
!25 = !{!9, !9, !26}
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !28, size: 64)
!28 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!29 = !{}
!30 = !DILocalVariable(name: "argc", arg: 1, scope: !23, file: !3, line: 21, type: !9)
!31 = !DILocation(line: 21, column: 15, scope: !23)
!32 = !DILocalVariable(name: "argv", arg: 2, scope: !23, file: !3, line: 21, type: !26)
!33 = !DILocation(line: 21, column: 27, scope: !23)
!34 = !DILocalVariable(name: "tid_0", scope: !23, file: !3, line: 23, type: !35)
!35 = !DIDerivedType(tag: DW_TAG_typedef, name: "pthread_t", file: !36, line: 27, baseType: !37)
!36 = !DIFile(filename: "/usr/include/bits/pthreadtypes.h", directory: "", checksumkind: CSK_MD5, checksum: "cbf5435bd7bfed052b1a09633f314dde")
!37 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!38 = !DILocation(line: 23, column: 12, scope: !23)
!39 = !DILocalVariable(name: "tid_1", scope: !23, file: !3, line: 24, type: !35)
!40 = !DILocation(line: 24, column: 12, scope: !23)
!41 = !DILocalVariable(name: "tid_2", scope: !23, file: !3, line: 25, type: !35)
!42 = !DILocation(line: 25, column: 12, scope: !23)
!43 = !DILocalVariable(name: "tid_3", scope: !23, file: !3, line: 26, type: !35)
!44 = !DILocation(line: 26, column: 12, scope: !23)
!45 = !DILocalVariable(name: "r0", scope: !23, file: !3, line: 28, type: !6)
!46 = !DILocation(line: 28, column: 15, scope: !23)
!47 = !DILocation(line: 29, column: 6, scope: !48)
!48 = distinct !DILexicalBlock(scope: !23, file: !3, line: 29, column: 6)
!49 = !DILocation(line: 29, column: 44, scope: !48)
!50 = !DILocation(line: 29, column: 6, scope: !23)
!51 = !DILocation(line: 30, column: 3, scope: !52)
!52 = distinct !DILexicalBlock(scope: !48, file: !3, line: 29, column: 50)
!53 = !DILocalVariable(name: "r1", scope: !23, file: !3, line: 32, type: !6)
!54 = !DILocation(line: 32, column: 15, scope: !23)
!55 = !DILocation(line: 33, column: 6, scope: !56)
!56 = distinct !DILexicalBlock(scope: !23, file: !3, line: 33, column: 6)
!57 = !DILocation(line: 33, column: 44, scope: !56)
!58 = !DILocation(line: 33, column: 6, scope: !23)
!59 = !DILocation(line: 34, column: 3, scope: !60)
!60 = distinct !DILexicalBlock(scope: !56, file: !3, line: 33, column: 50)
!61 = !DILocalVariable(name: "r2", scope: !23, file: !3, line: 36, type: !6)
!62 = !DILocation(line: 36, column: 15, scope: !23)
!63 = !DILocation(line: 37, column: 6, scope: !64)
!64 = distinct !DILexicalBlock(scope: !23, file: !3, line: 37, column: 6)
!65 = !DILocation(line: 37, column: 44, scope: !64)
!66 = !DILocation(line: 37, column: 6, scope: !23)
!67 = !DILocation(line: 38, column: 3, scope: !68)
!68 = distinct !DILexicalBlock(scope: !64, file: !3, line: 37, column: 50)
!69 = !DILocalVariable(name: "r3", scope: !23, file: !3, line: 40, type: !6)
!70 = !DILocation(line: 40, column: 15, scope: !23)
!71 = !DILocation(line: 41, column: 6, scope: !72)
!72 = distinct !DILexicalBlock(scope: !23, file: !3, line: 41, column: 6)
!73 = !DILocation(line: 41, column: 44, scope: !72)
!74 = !DILocation(line: 41, column: 6, scope: !23)
!75 = !DILocation(line: 42, column: 3, scope: !76)
!76 = distinct !DILexicalBlock(scope: !72, file: !3, line: 41, column: 50)
!77 = !DILocation(line: 45, column: 15, scope: !23)
!78 = !DILocation(line: 45, column: 2, scope: !23)
!79 = !DILocation(line: 46, column: 15, scope: !23)
!80 = !DILocation(line: 46, column: 2, scope: !23)
!81 = !DILocation(line: 47, column: 15, scope: !23)
!82 = !DILocation(line: 47, column: 2, scope: !23)
!83 = !DILocation(line: 48, column: 15, scope: !23)
!84 = !DILocation(line: 48, column: 2, scope: !23)
!85 = !DILocation(line: 50, column: 9, scope: !23)
!86 = !DILocation(line: 50, column: 2, scope: !23)
!87 = !DILocation(line: 51, column: 1, scope: !23)
!88 = distinct !DISubprogram(name: "or", scope: !3, file: !3, line: 12, type: !89, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !29)
!89 = !DISubroutineType(types: !90)
!90 = !{!11, !11}
!91 = !DILocalVariable(name: "arg", arg: 1, scope: !88, file: !3, line: 12, type: !11)
!92 = !DILocation(line: 12, column: 23, scope: !88)
!93 = !DILocalVariable(name: "r", scope: !88, file: !3, line: 13, type: !5)
!94 = !DILocation(line: 13, column: 16, scope: !88)
!95 = !DILocation(line: 13, column: 37, scope: !88)
!96 = !DILocalVariable(name: "i", scope: !97, file: !3, line: 14, type: !9)
!97 = distinct !DILexicalBlock(scope: !88, file: !3, line: 14, column: 2)
!98 = !DILocation(line: 14, column: 11, scope: !97)
!99 = !DILocation(line: 14, column: 15, scope: !97)
!100 = !DILocation(line: 14, column: 18, scope: !97)
!101 = !DILocation(line: 14, column: 7, scope: !97)
!102 = !DILocation(line: 14, column: 24, scope: !103)
!103 = distinct !DILexicalBlock(scope: !97, file: !3, line: 14, column: 2)
!104 = !DILocation(line: 14, column: 29, scope: !103)
!105 = !DILocation(line: 14, column: 32, scope: !103)
!106 = !DILocation(line: 14, column: 26, scope: !103)
!107 = !DILocation(line: 14, column: 2, scope: !97)
!108 = !DILocation(line: 15, column: 39, scope: !109)
!109 = distinct !DILexicalBlock(scope: !103, file: !3, line: 14, column: 41)
!110 = !DILocation(line: 15, column: 36, scope: !109)
!111 = !DILocation(line: 15, column: 32, scope: !109)
!112 = !DILocation(line: 15, column: 3, scope: !109)
!113 = !DILocation(line: 16, column: 2, scope: !109)
!114 = !DILocation(line: 14, column: 37, scope: !103)
!115 = !DILocation(line: 14, column: 2, scope: !103)
!116 = distinct !{!116, !107, !117, !118}
!117 = !DILocation(line: 16, column: 2, scope: !97)
!118 = !{!"llvm.loop.mustprogress"}
!119 = !DILocation(line: 18, column: 2, scope: !88)
