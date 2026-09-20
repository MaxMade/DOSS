; ModuleID = 'jitty_ticketlock/test.c'
source_filename = "jitty_ticketlock/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.lock_t = type { i64, [56 x i8], i64, [56 x i8] }

@counter = internal global i32 0, align 4, !dbg !0
@global_lock = internal global %struct.lock_t zeroinitializer, align 64, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !27 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !34, metadata !DIExpression()), !dbg !35
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !36, metadata !DIExpression()), !dbg !37
  call void @llvm.dbg.declare(metadata ptr %6, metadata !38, metadata !DIExpression()), !dbg !41
  store i64 0, ptr %6, align 8, !dbg !41
  call void @llvm.dbg.declare(metadata ptr %7, metadata !42, metadata !DIExpression()), !dbg !43
  store i64 0, ptr %7, align 8, !dbg !43
  %8 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !44
  %9 = icmp ne i32 %8, 0, !dbg !46
  br i1 %9, label %10, label %11, !dbg !47

10:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !48
  br label %21, !dbg !48

11:                                               ; preds = %2
  %12 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !50
  %13 = icmp ne i32 %12, 0, !dbg !52
  br i1 %13, label %14, label %15, !dbg !53

14:                                               ; preds = %11
  store i32 -1, ptr %3, align 4, !dbg !54
  br label %21, !dbg !54

15:                                               ; preds = %11
  %16 = load i64, ptr %6, align 8, !dbg !56
  %17 = call i32 @pthread_join(i64 noundef %16, ptr noundef null), !dbg !57
  %18 = load i64, ptr %7, align 8, !dbg !58
  %19 = call i32 @pthread_join(i64 noundef %18, ptr noundef null), !dbg !59
  %20 = load volatile i32, ptr @counter, align 4, !dbg !60
  store i32 %20, ptr %3, align 4, !dbg !61
  br label %21, !dbg !61

21:                                               ; preds = %15, %14, %10
  %22 = load i32, ptr %3, align 4, !dbg !62
  ret i32 %22, !dbg !62
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @increment(ptr noundef %0) #0 !dbg !63 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !66, metadata !DIExpression()), !dbg !67
  %4 = load ptr, ptr %2, align 8, !dbg !68
  call void @llvm.dbg.declare(metadata ptr %3, metadata !69, metadata !DIExpression()), !dbg !71
  store i32 0, ptr %3, align 4, !dbg !71
  br label %5, !dbg !72

5:                                                ; preds = %11, %1
  %6 = load i32, ptr %3, align 4, !dbg !73
  %7 = icmp slt i32 %6, 12345678, !dbg !75
  br i1 %7, label %8, label %14, !dbg !76

8:                                                ; preds = %5
  call void @lock(ptr noundef @global_lock), !dbg !77
  %9 = load volatile i32, ptr @counter, align 4, !dbg !79
  %10 = add nsw i32 %9, 1, !dbg !79
  store volatile i32 %10, ptr @counter, align 4, !dbg !79
  call void @unlock(ptr noundef @global_lock), !dbg !80
  br label %11, !dbg !81

11:                                               ; preds = %8
  %12 = load i32, ptr %3, align 4, !dbg !82
  %13 = add nsw i32 %12, 1, !dbg !82
  store i32 %13, ptr %3, align 4, !dbg !82
  br label %5, !dbg !83, !llvm.loop !84

14:                                               ; preds = %5
  ret ptr null, !dbg !87
}

declare i32 @pthread_join(i64 noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define internal void @lock(ptr noundef %0) #0 !dbg !88 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !92, metadata !DIExpression()), !dbg !93
  call void @llvm.dbg.declare(metadata ptr %3, metadata !94, metadata !DIExpression()), !dbg !95
  %7 = load ptr, ptr %2, align 8, !dbg !96
  %8 = getelementptr inbounds %struct.lock_t, ptr %7, i32 0, i32 2, !dbg !97
  store i64 1, ptr %4, align 8, !dbg !98
  %9 = load i64, ptr %4, align 8, !dbg !98
  %10 = atomicrmw add ptr %8, i64 %9 monotonic, align 64, !dbg !98
  store i64 %10, ptr %5, align 8, !dbg !98
  %11 = load i64, ptr %5, align 8, !dbg !98
  store i64 %11, ptr %3, align 8, !dbg !95
  br label %12, !dbg !99

12:                                               ; preds = %19, %1
  %13 = load i64, ptr %3, align 8, !dbg !100
  %14 = load ptr, ptr %2, align 8, !dbg !101
  %15 = getelementptr inbounds %struct.lock_t, ptr %14, i32 0, i32 0, !dbg !102
  %16 = load atomic i64, ptr %15 acquire, align 64, !dbg !103
  store i64 %16, ptr %6, align 8, !dbg !103
  %17 = load i64, ptr %6, align 8, !dbg !103
  %18 = icmp ne i64 %13, %17, !dbg !104
  br i1 %18, label %19, label %20, !dbg !99

19:                                               ; preds = %12
  br label %12, !dbg !99, !llvm.loop !105

20:                                               ; preds = %12
  ret void, !dbg !107
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @unlock(ptr noundef %0) #0 !dbg !108 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !109, metadata !DIExpression()), !dbg !110
  call void @llvm.dbg.declare(metadata ptr %3, metadata !111, metadata !DIExpression()), !dbg !112
  %6 = load ptr, ptr %2, align 8, !dbg !113
  %7 = getelementptr inbounds %struct.lock_t, ptr %6, i32 0, i32 0, !dbg !114
  %8 = load atomic i64, ptr %7 monotonic, align 64, !dbg !115
  store i64 %8, ptr %4, align 8, !dbg !115
  %9 = load i64, ptr %4, align 8, !dbg !115
  %10 = add i64 %9, 1, !dbg !116
  store i64 %10, ptr %3, align 8, !dbg !112
  %11 = load ptr, ptr %2, align 8, !dbg !117
  %12 = getelementptr inbounds %struct.lock_t, ptr %11, i32 0, i32 0, !dbg !118
  %13 = load i64, ptr %3, align 8, !dbg !119
  store i64 %13, ptr %5, align 8, !dbg !120
  %14 = load i64, ptr %5, align 8, !dbg !120
  store atomic i64 %14, ptr %12 release, align 64, !dbg !120
  ret void, !dbg !121
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!19, !20, !21, !22, !23, !24, !25}
!llvm.ident = !{!26}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "counter", scope: !2, file: !3, line: 9, type: !17, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !6, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "jitty_ticketlock/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "b89e09a134058b5e9ea7d5ad46aca2c6")
!4 = !{!5}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!6 = !{!7, !0}
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(name: "global_lock", scope: !2, file: !3, line: 8, type: !9, isLocal: true, isDefinition: true)
!9 = !DIDerivedType(tag: DW_TAG_typedef, name: "lock_t", file: !3, line: 6, baseType: !10)
!10 = distinct !DICompositeType(tag: DW_TAG_structure_type, file: !3, line: 3, size: 1024, elements: !11)
!11 = !{!12, !16}
!12 = !DIDerivedType(tag: DW_TAG_member, name: "serving", scope: !10, file: !3, line: 4, baseType: !13, size: 64, align: 512)
!13 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !14, line: 18, baseType: !15)
!14 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!15 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!16 = !DIDerivedType(tag: DW_TAG_member, name: "ticket", scope: !10, file: !3, line: 5, baseType: !13, size: 64, align: 512, offset: 512)
!17 = !DIDerivedType(tag: DW_TAG_volatile_type, baseType: !18)
!18 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!19 = !{i32 7, !"Dwarf Version", i32 5}
!20 = !{i32 2, !"Debug Info Version", i32 3}
!21 = !{i32 1, !"wchar_size", i32 4}
!22 = !{i32 8, !"PIC Level", i32 2}
!23 = !{i32 7, !"PIE Level", i32 2}
!24 = !{i32 7, !"uwtable", i32 2}
!25 = !{i32 7, !"frame-pointer", i32 2}
!26 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!27 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 40, type: !28, scopeLine: 41, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !33)
!28 = !DISubroutineType(types: !29)
!29 = !{!18, !18, !30}
!30 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !31, size: 64)
!31 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !32, size: 64)
!32 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!33 = !{}
!34 = !DILocalVariable(name: "argc", arg: 1, scope: !27, file: !3, line: 40, type: !18)
!35 = !DILocation(line: 40, column: 15, scope: !27)
!36 = !DILocalVariable(name: "argv", arg: 2, scope: !27, file: !3, line: 40, type: !30)
!37 = !DILocation(line: 40, column: 27, scope: !27)
!38 = !DILocalVariable(name: "tid_0", scope: !27, file: !3, line: 42, type: !39)
!39 = !DIDerivedType(tag: DW_TAG_typedef, name: "pthread_t", file: !40, line: 27, baseType: !15)
!40 = !DIFile(filename: "/usr/include/bits/pthreadtypes.h", directory: "", checksumkind: CSK_MD5, checksum: "cbf5435bd7bfed052b1a09633f314dde")
!41 = !DILocation(line: 42, column: 12, scope: !27)
!42 = !DILocalVariable(name: "tid_1", scope: !27, file: !3, line: 43, type: !39)
!43 = !DILocation(line: 43, column: 12, scope: !27)
!44 = !DILocation(line: 44, column: 6, scope: !45)
!45 = distinct !DILexicalBlock(scope: !27, file: !3, line: 44, column: 6)
!46 = !DILocation(line: 44, column: 52, scope: !45)
!47 = !DILocation(line: 44, column: 6, scope: !27)
!48 = !DILocation(line: 45, column: 3, scope: !49)
!49 = distinct !DILexicalBlock(scope: !45, file: !3, line: 44, column: 58)
!50 = !DILocation(line: 47, column: 6, scope: !51)
!51 = distinct !DILexicalBlock(scope: !27, file: !3, line: 47, column: 6)
!52 = !DILocation(line: 47, column: 52, scope: !51)
!53 = !DILocation(line: 47, column: 6, scope: !27)
!54 = !DILocation(line: 48, column: 3, scope: !55)
!55 = distinct !DILexicalBlock(scope: !51, file: !3, line: 47, column: 58)
!56 = !DILocation(line: 51, column: 15, scope: !27)
!57 = !DILocation(line: 51, column: 2, scope: !27)
!58 = !DILocation(line: 52, column: 15, scope: !27)
!59 = !DILocation(line: 52, column: 2, scope: !27)
!60 = !DILocation(line: 54, column: 9, scope: !27)
!61 = !DILocation(line: 54, column: 2, scope: !27)
!62 = !DILocation(line: 55, column: 1, scope: !27)
!63 = distinct !DISubprogram(name: "increment", scope: !3, file: !3, line: 28, type: !64, scopeLine: 28, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !33)
!64 = !DISubroutineType(types: !65)
!65 = !{!5, !5}
!66 = !DILocalVariable(name: "arg", arg: 1, scope: !63, file: !3, line: 28, type: !5)
!67 = !DILocation(line: 28, column: 30, scope: !63)
!68 = !DILocation(line: 29, column: 9, scope: !63)
!69 = !DILocalVariable(name: "i", scope: !70, file: !3, line: 31, type: !18)
!70 = distinct !DILexicalBlock(scope: !63, file: !3, line: 31, column: 2)
!71 = !DILocation(line: 31, column: 11, scope: !70)
!72 = !DILocation(line: 31, column: 7, scope: !70)
!73 = !DILocation(line: 31, column: 18, scope: !74)
!74 = distinct !DILexicalBlock(scope: !70, file: !3, line: 31, column: 2)
!75 = !DILocation(line: 31, column: 20, scope: !74)
!76 = !DILocation(line: 31, column: 2, scope: !70)
!77 = !DILocation(line: 32, column: 3, scope: !78)
!78 = distinct !DILexicalBlock(scope: !74, file: !3, line: 31, column: 37)
!79 = !DILocation(line: 33, column: 11, scope: !78)
!80 = !DILocation(line: 34, column: 3, scope: !78)
!81 = !DILocation(line: 35, column: 2, scope: !78)
!82 = !DILocation(line: 31, column: 33, scope: !74)
!83 = !DILocation(line: 31, column: 2, scope: !74)
!84 = distinct !{!84, !76, !85, !86}
!85 = !DILocation(line: 35, column: 2, scope: !70)
!86 = !{!"llvm.loop.mustprogress"}
!87 = !DILocation(line: 37, column: 2, scope: !63)
!88 = distinct !DISubprogram(name: "lock", scope: !3, file: !3, line: 17, type: !89, scopeLine: 17, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !33)
!89 = !DISubroutineType(types: !90)
!90 = !{null, !91}
!91 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !9, size: 64)
!92 = !DILocalVariable(name: "lock", arg: 1, scope: !88, file: !3, line: 17, type: !91)
!93 = !DILocation(line: 17, column: 26, scope: !88)
!94 = !DILocalVariable(name: "myticket", scope: !88, file: !3, line: 18, type: !13)
!95 = !DILocation(line: 18, column: 9, scope: !88)
!96 = !DILocation(line: 18, column: 40, scope: !88)
!97 = !DILocation(line: 18, column: 46, scope: !88)
!98 = !DILocation(line: 18, column: 20, scope: !88)
!99 = !DILocation(line: 19, column: 2, scope: !88)
!100 = !DILocation(line: 19, column: 9, scope: !88)
!101 = !DILocation(line: 19, column: 38, scope: !88)
!102 = !DILocation(line: 19, column: 44, scope: !88)
!103 = !DILocation(line: 19, column: 21, scope: !88)
!104 = !DILocation(line: 19, column: 18, scope: !88)
!105 = distinct !{!105, !99, !106, !86}
!106 = !DILocation(line: 20, column: 2, scope: !88)
!107 = !DILocation(line: 21, column: 1, scope: !88)
!108 = distinct !DISubprogram(name: "unlock", scope: !3, file: !3, line: 23, type: !89, scopeLine: 23, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !33)
!109 = !DILocalVariable(name: "lock", arg: 1, scope: !108, file: !3, line: 23, type: !91)
!110 = !DILocation(line: 23, column: 28, scope: !108)
!111 = !DILocalVariable(name: "nextserving", scope: !108, file: !3, line: 24, type: !13)
!112 = !DILocation(line: 24, column: 9, scope: !108)
!113 = !DILocation(line: 24, column: 40, scope: !108)
!114 = !DILocation(line: 24, column: 46, scope: !108)
!115 = !DILocation(line: 24, column: 23, scope: !108)
!116 = !DILocation(line: 24, column: 73, scope: !108)
!117 = !DILocation(line: 25, column: 20, scope: !108)
!118 = !DILocation(line: 25, column: 26, scope: !108)
!119 = !DILocation(line: 25, column: 35, scope: !108)
!120 = !DILocation(line: 25, column: 2, scope: !108)
!121 = !DILocation(line: 26, column: 1, scope: !108)
