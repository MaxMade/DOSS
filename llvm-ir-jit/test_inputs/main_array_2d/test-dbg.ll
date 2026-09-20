; ModuleID = 'main_array_2d/test.c'
source_filename = "main_array_2d/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.values = private unnamed_addr constant [3 x [8 x i8]] [[8 x i8] c"\00\01\02\03\04\05\06\07", [8 x i8] c"\08\09\0A\0B\0C\0D\0E\0F", [8 x i8] c"\10\11\12\13\14\15\16\17"], align 16
@.str = private unnamed_addr constant [21 x i8] c"values[%d][%d] = %d\0A\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1, !dbg !7

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !22 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [3 x [8 x i8]], align 16
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  call void @llvm.dbg.declare(metadata ptr %6, metadata !33, metadata !DIExpression()), !dbg !38
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.values, i64 24, i1 false), !dbg !38
  call void @llvm.dbg.declare(metadata ptr %7, metadata !39, metadata !DIExpression()), !dbg !40
  store i32 0, ptr %7, align 4, !dbg !40
  call void @llvm.dbg.declare(metadata ptr %8, metadata !41, metadata !DIExpression()), !dbg !43
  store i32 0, ptr %8, align 4, !dbg !43
  br label %10, !dbg !44

10:                                               ; preds = %43, %2
  %11 = load i32, ptr %8, align 4, !dbg !45
  %12 = icmp slt i32 %11, 3, !dbg !47
  br i1 %12, label %13, label %46, !dbg !48

13:                                               ; preds = %10
  call void @llvm.dbg.declare(metadata ptr %9, metadata !49, metadata !DIExpression()), !dbg !52
  store i32 0, ptr %9, align 4, !dbg !52
  br label %14, !dbg !53

14:                                               ; preds = %39, %13
  %15 = load i32, ptr %9, align 4, !dbg !54
  %16 = icmp slt i32 %15, 8, !dbg !56
  br i1 %16, label %17, label %42, !dbg !57

17:                                               ; preds = %14
  %18 = load i32, ptr %8, align 4, !dbg !58
  %19 = load i32, ptr %9, align 4, !dbg !60
  %20 = load i32, ptr %8, align 4, !dbg !61
  %21 = sext i32 %20 to i64, !dbg !62
  %22 = getelementptr inbounds [3 x [8 x i8]], ptr %6, i64 0, i64 %21, !dbg !62
  %23 = load i32, ptr %9, align 4, !dbg !63
  %24 = sext i32 %23 to i64, !dbg !62
  %25 = getelementptr inbounds [8 x i8], ptr %22, i64 0, i64 %24, !dbg !62
  %26 = load i8, ptr %25, align 1, !dbg !62
  %27 = sext i8 %26 to i32, !dbg !62
  %28 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %18, i32 noundef %19, i32 noundef %27), !dbg !64
  %29 = load i32, ptr %8, align 4, !dbg !65
  %30 = sext i32 %29 to i64, !dbg !66
  %31 = getelementptr inbounds [3 x [8 x i8]], ptr %6, i64 0, i64 %30, !dbg !66
  %32 = load i32, ptr %9, align 4, !dbg !67
  %33 = sext i32 %32 to i64, !dbg !66
  %34 = getelementptr inbounds [8 x i8], ptr %31, i64 0, i64 %33, !dbg !66
  %35 = load i8, ptr %34, align 1, !dbg !66
  %36 = sext i8 %35 to i32, !dbg !66
  %37 = load i32, ptr %7, align 4, !dbg !68
  %38 = add nsw i32 %37, %36, !dbg !68
  store i32 %38, ptr %7, align 4, !dbg !68
  br label %39, !dbg !69

39:                                               ; preds = %17
  %40 = load i32, ptr %9, align 4, !dbg !70
  %41 = add nsw i32 %40, 1, !dbg !70
  store i32 %41, ptr %9, align 4, !dbg !70
  br label %14, !dbg !71, !llvm.loop !72

42:                                               ; preds = %14
  br label %43, !dbg !75

43:                                               ; preds = %42
  %44 = load i32, ptr %8, align 4, !dbg !76
  %45 = add nsw i32 %44, 1, !dbg !76
  store i32 %45, ptr %8, align 4, !dbg !76
  br label %10, !dbg !77, !llvm.loop !78

46:                                               ; preds = %10
  %47 = load i32, ptr %7, align 4, !dbg !80
  %48 = call i32 (ptr, ...) @printf(ptr noundef @.str.1, i32 noundef %47), !dbg !81
  ret i32 0, !dbg !82
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

declare i32 @printf(ptr noundef, ...) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!12}
!llvm.module.flags = !{!14, !15, !16, !17, !18, !19, !20}
!llvm.ident = !{!21}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 14, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "main_array_2d/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "aa27b71704b920f1963df0acd596dd61")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 168, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 21)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 19, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 32, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 4)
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
!22 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 3, type: !23, scopeLine: 4, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !12, retainedNodes: !28)
!23 = !DISubroutineType(types: !24)
!24 = !{!25, !25, !26}
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !27, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!28 = !{}
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !22, file: !2, line: 3, type: !25)
!30 = !DILocation(line: 3, column: 15, scope: !22)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !22, file: !2, line: 3, type: !26)
!32 = !DILocation(line: 3, column: 27, scope: !22)
!33 = !DILocalVariable(name: "values", scope: !22, file: !2, line: 5, type: !34)
!34 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 192, elements: !35)
!35 = !{!36, !37}
!36 = !DISubrange(count: 3)
!37 = !DISubrange(count: 8)
!38 = !DILocation(line: 5, column: 7, scope: !22)
!39 = !DILocalVariable(name: "sum", scope: !22, file: !2, line: 11, type: !25)
!40 = !DILocation(line: 11, column: 6, scope: !22)
!41 = !DILocalVariable(name: "i", scope: !42, file: !2, line: 12, type: !25)
!42 = distinct !DILexicalBlock(scope: !22, file: !2, line: 12, column: 2)
!43 = !DILocation(line: 12, column: 11, scope: !42)
!44 = !DILocation(line: 12, column: 7, scope: !42)
!45 = !DILocation(line: 12, column: 18, scope: !46)
!46 = distinct !DILexicalBlock(scope: !42, file: !2, line: 12, column: 2)
!47 = !DILocation(line: 12, column: 20, scope: !46)
!48 = !DILocation(line: 12, column: 2, scope: !42)
!49 = !DILocalVariable(name: "j", scope: !50, file: !2, line: 13, type: !25)
!50 = distinct !DILexicalBlock(scope: !51, file: !2, line: 13, column: 3)
!51 = distinct !DILexicalBlock(scope: !46, file: !2, line: 12, column: 30)
!52 = !DILocation(line: 13, column: 12, scope: !50)
!53 = !DILocation(line: 13, column: 8, scope: !50)
!54 = !DILocation(line: 13, column: 19, scope: !55)
!55 = distinct !DILexicalBlock(scope: !50, file: !2, line: 13, column: 3)
!56 = !DILocation(line: 13, column: 21, scope: !55)
!57 = !DILocation(line: 13, column: 3, scope: !50)
!58 = !DILocation(line: 14, column: 36, scope: !59)
!59 = distinct !DILexicalBlock(scope: !55, file: !2, line: 13, column: 31)
!60 = !DILocation(line: 14, column: 39, scope: !59)
!61 = !DILocation(line: 14, column: 49, scope: !59)
!62 = !DILocation(line: 14, column: 42, scope: !59)
!63 = !DILocation(line: 14, column: 52, scope: !59)
!64 = !DILocation(line: 14, column: 4, scope: !59)
!65 = !DILocation(line: 15, column: 18, scope: !59)
!66 = !DILocation(line: 15, column: 11, scope: !59)
!67 = !DILocation(line: 15, column: 21, scope: !59)
!68 = !DILocation(line: 15, column: 8, scope: !59)
!69 = !DILocation(line: 16, column: 3, scope: !59)
!70 = !DILocation(line: 13, column: 27, scope: !55)
!71 = !DILocation(line: 13, column: 3, scope: !55)
!72 = distinct !{!72, !57, !73, !74}
!73 = !DILocation(line: 16, column: 3, scope: !50)
!74 = !{!"llvm.loop.mustprogress"}
!75 = !DILocation(line: 17, column: 2, scope: !51)
!76 = !DILocation(line: 12, column: 26, scope: !46)
!77 = !DILocation(line: 12, column: 2, scope: !46)
!78 = distinct !{!78, !48, !79, !74}
!79 = !DILocation(line: 17, column: 2, scope: !42)
!80 = !DILocation(line: 19, column: 17, scope: !22)
!81 = !DILocation(line: 19, column: 2, scope: !22)
!82 = !DILocation(line: 21, column: 2, scope: !22)
