; ModuleID = 'jitty_spinlock/test.c'
source_filename = "jitty_spinlock/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@counter = internal global i32 0, align 4, !dbg !0
@global_lock = internal global i64 0, align 64, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !21 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !28, metadata !DIExpression()), !dbg !29
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !30, metadata !DIExpression()), !dbg !31
  call void @llvm.dbg.declare(metadata ptr %6, metadata !32, metadata !DIExpression()), !dbg !36
  store i64 0, ptr %6, align 8, !dbg !36
  call void @llvm.dbg.declare(metadata ptr %7, metadata !37, metadata !DIExpression()), !dbg !38
  store i64 0, ptr %7, align 8, !dbg !38
  %8 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !39
  %9 = icmp ne i32 %8, 0, !dbg !41
  br i1 %9, label %10, label %11, !dbg !42

10:                                               ; preds = %2
  store i32 -1, ptr %3, align 4, !dbg !43
  br label %21, !dbg !43

11:                                               ; preds = %2
  %12 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @increment, ptr noundef null) #4, !dbg !45
  %13 = icmp ne i32 %12, 0, !dbg !47
  br i1 %13, label %14, label %15, !dbg !48

14:                                               ; preds = %11
  store i32 -1, ptr %3, align 4, !dbg !49
  br label %21, !dbg !49

15:                                               ; preds = %11
  %16 = load i64, ptr %6, align 8, !dbg !51
  %17 = call i32 @pthread_join(i64 noundef %16, ptr noundef null), !dbg !52
  %18 = load i64, ptr %7, align 8, !dbg !53
  %19 = call i32 @pthread_join(i64 noundef %18, ptr noundef null), !dbg !54
  %20 = load volatile i32, ptr @counter, align 4, !dbg !55
  store i32 %20, ptr %3, align 4, !dbg !56
  br label %21, !dbg !56

21:                                               ; preds = %15, %14, %10
  %22 = load i32, ptr %3, align 4, !dbg !57
  ret i32 %22, !dbg !57
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @increment(ptr noundef %0) #0 !dbg !58 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !61, metadata !DIExpression()), !dbg !62
  %4 = load ptr, ptr %2, align 8, !dbg !63
  call void @llvm.dbg.declare(metadata ptr %3, metadata !64, metadata !DIExpression()), !dbg !66
  store i32 0, ptr %3, align 4, !dbg !66
  br label %5, !dbg !67

5:                                                ; preds = %11, %1
  %6 = load i32, ptr %3, align 4, !dbg !68
  %7 = icmp slt i32 %6, 12345678, !dbg !70
  br i1 %7, label %8, label %14, !dbg !71

8:                                                ; preds = %5
  call void @lock(ptr noundef @global_lock), !dbg !72
  %9 = load volatile i32, ptr @counter, align 4, !dbg !74
  %10 = add nsw i32 %9, 1, !dbg !74
  store volatile i32 %10, ptr @counter, align 4, !dbg !74
  call void @unlock(ptr noundef @global_lock), !dbg !75
  br label %11, !dbg !76

11:                                               ; preds = %8
  %12 = load i32, ptr %3, align 4, !dbg !77
  %13 = add nsw i32 %12, 1, !dbg !77
  store i32 %13, ptr %3, align 4, !dbg !77
  br label %5, !dbg !78, !llvm.loop !79

14:                                               ; preds = %5
  ret ptr null, !dbg !82
}

declare i32 @pthread_join(i64 noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define internal void @lock(ptr noundef %0) #0 !dbg !83 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !87, metadata !DIExpression()), !dbg !88
  br label %3, !dbg !89

3:                                                ; preds = %7, %1
  %4 = load ptr, ptr %2, align 8, !dbg !90
  %5 = atomicrmw xchg ptr %4, i8 1 acquire, align 64, !dbg !91
  %6 = icmp ne i8 %5, 0, !dbg !91
  br i1 %6, label %7, label %8, !dbg !89

7:                                                ; preds = %3
  br label %3, !dbg !89, !llvm.loop !92

8:                                                ; preds = %3
  ret void, !dbg !94
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @unlock(ptr noundef %0) #0 !dbg !95 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !96, metadata !DIExpression()), !dbg !97
  %3 = load ptr, ptr %2, align 8, !dbg !98
  store atomic i8 0, ptr %3 release, align 64, !dbg !99
  ret void, !dbg !100
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!13, !14, !15, !16, !17, !18, !19}
!llvm.ident = !{!20}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "counter", scope: !2, file: !3, line: 6, type: !11, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !6, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "jitty_spinlock/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "14db9fd16274e61e6342397a2907f4ca")
!4 = !{!5}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!6 = !{!7, !0}
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(name: "global_lock", scope: !2, file: !3, line: 5, type: !9, isLocal: true, isDefinition: true)
!9 = !DIDerivedType(tag: DW_TAG_typedef, name: "lock_t", file: !3, line: 3, baseType: !10, align: 512)
!10 = !DIBasicType(name: "long", size: 64, encoding: DW_ATE_signed)
!11 = !DIDerivedType(tag: DW_TAG_volatile_type, baseType: !12)
!12 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!13 = !{i32 7, !"Dwarf Version", i32 5}
!14 = !{i32 2, !"Debug Info Version", i32 3}
!15 = !{i32 1, !"wchar_size", i32 4}
!16 = !{i32 8, !"PIC Level", i32 2}
!17 = !{i32 7, !"PIE Level", i32 2}
!18 = !{i32 7, !"uwtable", i32 2}
!19 = !{i32 7, !"frame-pointer", i32 2}
!20 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!21 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 33, type: !22, scopeLine: 34, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !27)
!22 = !DISubroutineType(types: !23)
!23 = !{!12, !12, !24}
!24 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !25, size: 64)
!25 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !26, size: 64)
!26 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!27 = !{}
!28 = !DILocalVariable(name: "argc", arg: 1, scope: !21, file: !3, line: 33, type: !12)
!29 = !DILocation(line: 33, column: 15, scope: !21)
!30 = !DILocalVariable(name: "argv", arg: 2, scope: !21, file: !3, line: 33, type: !24)
!31 = !DILocation(line: 33, column: 27, scope: !21)
!32 = !DILocalVariable(name: "tid_0", scope: !21, file: !3, line: 35, type: !33)
!33 = !DIDerivedType(tag: DW_TAG_typedef, name: "pthread_t", file: !34, line: 27, baseType: !35)
!34 = !DIFile(filename: "/usr/include/bits/pthreadtypes.h", directory: "", checksumkind: CSK_MD5, checksum: "cbf5435bd7bfed052b1a09633f314dde")
!35 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!36 = !DILocation(line: 35, column: 12, scope: !21)
!37 = !DILocalVariable(name: "tid_1", scope: !21, file: !3, line: 36, type: !33)
!38 = !DILocation(line: 36, column: 12, scope: !21)
!39 = !DILocation(line: 37, column: 6, scope: !40)
!40 = distinct !DILexicalBlock(scope: !21, file: !3, line: 37, column: 6)
!41 = !DILocation(line: 37, column: 52, scope: !40)
!42 = !DILocation(line: 37, column: 6, scope: !21)
!43 = !DILocation(line: 38, column: 3, scope: !44)
!44 = distinct !DILexicalBlock(scope: !40, file: !3, line: 37, column: 58)
!45 = !DILocation(line: 40, column: 6, scope: !46)
!46 = distinct !DILexicalBlock(scope: !21, file: !3, line: 40, column: 6)
!47 = !DILocation(line: 40, column: 52, scope: !46)
!48 = !DILocation(line: 40, column: 6, scope: !21)
!49 = !DILocation(line: 41, column: 3, scope: !50)
!50 = distinct !DILexicalBlock(scope: !46, file: !3, line: 40, column: 58)
!51 = !DILocation(line: 44, column: 15, scope: !21)
!52 = !DILocation(line: 44, column: 2, scope: !21)
!53 = !DILocation(line: 45, column: 15, scope: !21)
!54 = !DILocation(line: 45, column: 2, scope: !21)
!55 = !DILocation(line: 47, column: 9, scope: !21)
!56 = !DILocation(line: 47, column: 2, scope: !21)
!57 = !DILocation(line: 48, column: 1, scope: !21)
!58 = distinct !DISubprogram(name: "increment", scope: !3, file: !3, line: 21, type: !59, scopeLine: 21, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !27)
!59 = !DISubroutineType(types: !60)
!60 = !{!5, !5}
!61 = !DILocalVariable(name: "arg", arg: 1, scope: !58, file: !3, line: 21, type: !5)
!62 = !DILocation(line: 21, column: 30, scope: !58)
!63 = !DILocation(line: 22, column: 9, scope: !58)
!64 = !DILocalVariable(name: "i", scope: !65, file: !3, line: 24, type: !12)
!65 = distinct !DILexicalBlock(scope: !58, file: !3, line: 24, column: 2)
!66 = !DILocation(line: 24, column: 11, scope: !65)
!67 = !DILocation(line: 24, column: 7, scope: !65)
!68 = !DILocation(line: 24, column: 18, scope: !69)
!69 = distinct !DILexicalBlock(scope: !65, file: !3, line: 24, column: 2)
!70 = !DILocation(line: 24, column: 20, scope: !69)
!71 = !DILocation(line: 24, column: 2, scope: !65)
!72 = !DILocation(line: 25, column: 3, scope: !73)
!73 = distinct !DILexicalBlock(scope: !69, file: !3, line: 24, column: 37)
!74 = !DILocation(line: 26, column: 11, scope: !73)
!75 = !DILocation(line: 27, column: 3, scope: !73)
!76 = !DILocation(line: 28, column: 2, scope: !73)
!77 = !DILocation(line: 24, column: 33, scope: !69)
!78 = !DILocation(line: 24, column: 2, scope: !69)
!79 = distinct !{!79, !71, !80, !81}
!80 = !DILocation(line: 28, column: 2, scope: !65)
!81 = !{!"llvm.loop.mustprogress"}
!82 = !DILocation(line: 30, column: 2, scope: !58)
!83 = distinct !DISubprogram(name: "lock", scope: !3, file: !3, line: 13, type: !84, scopeLine: 13, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !27)
!84 = !DISubroutineType(types: !85)
!85 = !{null, !86}
!86 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !9, size: 64)
!87 = !DILocalVariable(name: "lock", arg: 1, scope: !83, file: !3, line: 13, type: !86)
!88 = !DILocation(line: 13, column: 26, scope: !83)
!89 = !DILocation(line: 14, column: 2, scope: !83)
!90 = !DILocation(line: 14, column: 30, scope: !83)
!91 = !DILocation(line: 14, column: 8, scope: !83)
!92 = distinct !{!92, !89, !93, !81}
!93 = !DILocation(line: 14, column: 54, scope: !83)
!94 = !DILocation(line: 15, column: 1, scope: !83)
!95 = distinct !DISubprogram(name: "unlock", scope: !3, file: !3, line: 17, type: !84, scopeLine: 17, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !2, retainedNodes: !27)
!96 = !DILocalVariable(name: "lock", arg: 1, scope: !95, file: !3, line: 17, type: !86)
!97 = !DILocation(line: 17, column: 28, scope: !95)
!98 = !DILocation(line: 18, column: 17, scope: !95)
!99 = !DILocation(line: 18, column: 2, scope: !95)
!100 = !DILocation(line: 19, column: 1, scope: !95)
