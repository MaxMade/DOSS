; ModuleID = 'var_args/test.c'
source_filename = "var_args/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @add(i32 noundef %0, ...) #0 !dbg !10 {
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  %4 = alloca [1 x %struct.__va_list_tag], align 16
  %5 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  call void @llvm.dbg.declare(metadata ptr %2, metadata !15, metadata !DIExpression()), !dbg !16
  call void @llvm.dbg.declare(metadata ptr %3, metadata !17, metadata !DIExpression()), !dbg !18
  store i32 0, ptr %3, align 4, !dbg !18
  call void @llvm.dbg.declare(metadata ptr %4, metadata !19, metadata !DIExpression()), !dbg !34
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %4, i64 0, i64 0, !dbg !35
  call void @llvm.va_start(ptr %6), !dbg !35
  call void @llvm.dbg.declare(metadata ptr %5, metadata !36, metadata !DIExpression()), !dbg !38
  store i32 0, ptr %5, align 4, !dbg !38
  br label %7, !dbg !39

7:                                                ; preds = %30, %1
  %8 = load i32, ptr %5, align 4, !dbg !40
  %9 = load i32, ptr %2, align 4, !dbg !42
  %10 = icmp slt i32 %8, %9, !dbg !43
  br i1 %10, label %11, label %33, !dbg !44

11:                                               ; preds = %7
  %12 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %4, i64 0, i64 0, !dbg !45
  %13 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 0, !dbg !45
  %14 = load i32, ptr %13, align 16, !dbg !45
  %15 = icmp ule i32 %14, 40, !dbg !45
  br i1 %15, label %16, label %21, !dbg !45

16:                                               ; preds = %11
  %17 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 3, !dbg !45
  %18 = load ptr, ptr %17, align 16, !dbg !45
  %19 = getelementptr i8, ptr %18, i32 %14, !dbg !45
  %20 = add i32 %14, 8, !dbg !45
  store i32 %20, ptr %13, align 16, !dbg !45
  br label %25, !dbg !45

21:                                               ; preds = %11
  %22 = getelementptr inbounds %struct.__va_list_tag, ptr %12, i32 0, i32 2, !dbg !45
  %23 = load ptr, ptr %22, align 8, !dbg !45
  %24 = getelementptr i8, ptr %23, i32 8, !dbg !45
  store ptr %24, ptr %22, align 8, !dbg !45
  br label %25, !dbg !45

25:                                               ; preds = %21, %16
  %26 = phi ptr [ %19, %16 ], [ %23, %21 ], !dbg !45
  %27 = load i32, ptr %26, align 4, !dbg !45
  %28 = load i32, ptr %3, align 4, !dbg !47
  %29 = add nsw i32 %28, %27, !dbg !47
  store i32 %29, ptr %3, align 4, !dbg !47
  br label %30, !dbg !48

30:                                               ; preds = %25
  %31 = load i32, ptr %5, align 4, !dbg !49
  %32 = add nsw i32 %31, 1, !dbg !49
  store i32 %32, ptr %5, align 4, !dbg !49
  br label %7, !dbg !50, !llvm.loop !51

33:                                               ; preds = %7
  %34 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %4, i64 0, i64 0, !dbg !54
  call void @llvm.va_end(ptr %34), !dbg !54
  %35 = load i32, ptr %3, align 4, !dbg !55
  ret i32 %35, !dbg !56
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !57 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !63, metadata !DIExpression()), !dbg !64
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !65, metadata !DIExpression()), !dbg !66
  %6 = call i32 (i32, ...) @add(i32 noundef 8, i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5, i32 noundef 6, i32 noundef 7, i32 noundef 8), !dbg !67
  ret i32 %6, !dbg !68
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "var_args/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "36c8b5fc5e53098eace400c5ae000865")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "add", scope: !1, file: !1, line: 3, type: !11, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, null}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !{}
!15 = !DILocalVariable(name: "num", arg: 1, scope: !10, file: !1, line: 3, type: !13)
!16 = !DILocation(line: 3, column: 13, scope: !10)
!17 = !DILocalVariable(name: "ret", scope: !10, file: !1, line: 4, type: !13)
!18 = !DILocation(line: 4, column: 6, scope: !10)
!19 = !DILocalVariable(name: "argptr", scope: !10, file: !1, line: 6, type: !20)
!20 = !DIDerivedType(tag: DW_TAG_typedef, name: "va_list", file: !21, line: 12, baseType: !22)
!21 = !DIFile(filename: "./include/__stdarg_va_list.h", directory: "", checksumkind: CSK_MD5, checksum: "7bd78a282b99fcfe41a9e3c566d14f7d")
!22 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !1, baseType: !23)
!23 = !DICompositeType(tag: DW_TAG_array_type, baseType: !24, size: 192, elements: !32)
!24 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !25)
!25 = !{!26, !28, !29, !31}
!26 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !24, file: !1, line: 6, baseType: !27, size: 32)
!27 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!28 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !24, file: !1, line: 6, baseType: !27, size: 32, offset: 32)
!29 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !24, file: !1, line: 6, baseType: !30, size: 64, offset: 64)
!30 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!31 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !24, file: !1, line: 6, baseType: !30, size: 64, offset: 128)
!32 = !{!33}
!33 = !DISubrange(count: 1)
!34 = !DILocation(line: 6, column: 10, scope: !10)
!35 = !DILocation(line: 7, column: 2, scope: !10)
!36 = !DILocalVariable(name: "i", scope: !37, file: !1, line: 8, type: !13)
!37 = distinct !DILexicalBlock(scope: !10, file: !1, line: 8, column: 2)
!38 = !DILocation(line: 8, column: 11, scope: !37)
!39 = !DILocation(line: 8, column: 7, scope: !37)
!40 = !DILocation(line: 8, column: 18, scope: !41)
!41 = distinct !DILexicalBlock(scope: !37, file: !1, line: 8, column: 2)
!42 = !DILocation(line: 8, column: 22, scope: !41)
!43 = !DILocation(line: 8, column: 20, scope: !41)
!44 = !DILocation(line: 8, column: 2, scope: !37)
!45 = !DILocation(line: 9, column: 10, scope: !46)
!46 = distinct !DILexicalBlock(scope: !41, file: !1, line: 8, column: 32)
!47 = !DILocation(line: 9, column: 7, scope: !46)
!48 = !DILocation(line: 10, column: 2, scope: !46)
!49 = !DILocation(line: 8, column: 28, scope: !41)
!50 = !DILocation(line: 8, column: 2, scope: !41)
!51 = distinct !{!51, !44, !52, !53}
!52 = !DILocation(line: 10, column: 2, scope: !37)
!53 = !{!"llvm.loop.mustprogress"}
!54 = !DILocation(line: 11, column: 2, scope: !10)
!55 = !DILocation(line: 13, column: 9, scope: !10)
!56 = !DILocation(line: 13, column: 2, scope: !10)
!57 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 16, type: !58, scopeLine: 16, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!58 = !DISubroutineType(types: !59)
!59 = !{!13, !13, !60}
!60 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !61, size: 64)
!61 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !62, size: 64)
!62 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!63 = !DILocalVariable(name: "argc", arg: 1, scope: !57, file: !1, line: 16, type: !13)
!64 = !DILocation(line: 16, column: 14, scope: !57)
!65 = !DILocalVariable(name: "argv", arg: 2, scope: !57, file: !1, line: 16, type: !60)
!66 = !DILocation(line: 16, column: 26, scope: !57)
!67 = !DILocation(line: 17, column: 9, scope: !57)
!68 = !DILocation(line: 17, column: 2, scope: !57)
